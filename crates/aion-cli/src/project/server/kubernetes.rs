//! Render the local Pod deployment for an opted-in, locked server.
use serde_json::{Value, json};

pub(super) struct Config {
    pub(super) port: u16,
    pub(super) paths: [String; 3],
    pub(super) grace_ms: u64,
}

impl Config {
    pub(super) fn render(&self, tag: &str, arch: &str) -> Value {
        let name = "aion-server";
        let labels = json!({"app.kubernetes.io/name": name});
        let probe = |path: &str, period: u64, failures: u64| {
            json!({
                "httpGet": {"path": path, "port": "http"},
                "periodSeconds": period,
                "failureThreshold": failures,
                "timeoutSeconds": 1
            })
        };
        let container = json!({
            "name": "server",
            "image": format!("docker.io/library/{tag}"),
            "imagePullPolicy": "Never",
            "args": ["--pod"],
            "env": [{
                "name": "AION_POD_IP",
                "valueFrom": {"fieldRef": {"fieldPath": "status.podIP"}}
            }],
            "ports": [{"name": "http", "containerPort": self.port}],
            "startupProbe": probe(&self.paths[2], 1, 30),
            "livenessProbe": probe(&self.paths[0], 5, 3),
            "readinessProbe": probe(&self.paths[1], 1, 3),
            "resources": {
                "requests": {"cpu": "25m", "memory": "16Mi"},
                "limits": {"cpu": "100m", "memory": "64Mi"}
            },
            "securityContext": {
                "allowPrivilegeEscalation": false,
                "readOnlyRootFilesystem": true,
                "capabilities": {"drop": ["ALL"]}
            }
        });
        let deployment = json!({
            "apiVersion": "apps/v1", "kind": "Deployment",
            "metadata": {"name": name},
            "spec": {
                "replicas": 3,
                "selector": {"matchLabels": labels},
                "template": {
                    "metadata": {"labels": labels},
                    "spec": {
                        "serviceAccountName": name,
                        "automountServiceAccountToken": false,
                        "enableServiceLinks": false,
                        "terminationGracePeriodSeconds": self.grace_ms.div_ceil(1000) + 5,
                        "nodeSelector": {"kubernetes.io/os": "linux", "kubernetes.io/arch": arch},
                        "securityContext": {
                            "runAsNonRoot": true, "runAsUser": 65532, "runAsGroup": 65532,
                            "seccompProfile": {"type": "RuntimeDefault"}
                        },
                        "containers": [container]
                    }
                }
            }
        });
        json!({
            "apiVersion": "v1",
            "kind": "List",
            "items": [
                {
                    "apiVersion": "v1", "kind": "ServiceAccount",
                    "metadata": {"name": name},
                    "automountServiceAccountToken": false
                },
                {
                    "apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
                    "metadata": {"name": name},
                    "spec": {
                        "podSelector": {"matchLabels": labels},
                        "policyTypes": ["Ingress", "Egress"],
                        "ingress": [{
                            "from": [{"podSelector": {}}],
                            "ports": [{"protocol": "TCP", "port": self.port}]
                        }],
                        "egress": []
                    }
                },
                {
                    "apiVersion": "v1", "kind": "Service",
                    "metadata": {"name": name},
                    "spec": {
                        "type": "ClusterIP",
                        "ipFamilyPolicy": "SingleStack",
                        "ipFamilies": ["IPv4"],
                        "selector": labels,
                        "ports": [{"name": "http", "port": self.port, "targetPort": "http"}]
                    }
                },
                deployment
            ]
        })
    }
}
