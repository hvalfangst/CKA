#[derive(Clone, PartialEq)]
pub struct Concept {
    pub title: String,
    pub command: String,
    pub description: Option<String>,
}

#[derive(Clone, PartialEq)]
pub struct Category {
    pub name: String,
    pub concepts: Vec<Concept>,
}

pub fn get_cka_concepts() -> Vec<Category> {
    vec![
        Category {
            name: "🏗️ Cluster Architecture & Installation".to_string(),
            concepts: vec![
                Concept {
                    title: "Initialize cluster with kubeadm".to_string(),
                    command: r#"kubeadm init --pod-network-cidr=10.244.0.0/16 \
  --apiserver-advertise-address=<MASTER_IP>"#.to_string(),
                    description: Some("⚡ EXAM TIP: Initialize control plane with pod network CIDR".to_string()),
                },
                Concept {
                    title: "Generate join command for workers".to_string(),
                    command: "kubeadm token create --print-join-command".to_string(),
                    description: Some("Get command to join worker nodes to cluster".to_string()),
                },
                Concept {
                    title: "Join worker node to cluster".to_string(),
                    command: r#"kubeadm join <MASTER_IP>:6443 --token <TOKEN> \
  --discovery-token-ca-cert-hash sha256:<HASH>"#.to_string(),
                    description: None,
                },
                Concept {
                    title: "Setup kubeconfig for kubectl".to_string(),
                    command: r#"mkdir -p $HOME/.kube
sudo cp -i /etc/kubernetes/admin.conf $HOME/.kube/config
sudo chown $(id -u):$(id -g) $HOME/.kube/config"#.to_string(),
                    description: Some("Required after kubeadm init on control plane".to_string()),
                },
                Concept {
                    title: "Install CNI plugin (Calico)".to_string(),
                    command: "kubectl apply -f https://docs.projectcalico.org/manifests/calico.yaml".to_string(),
                    description: Some("⚡ EXAM TIP: Cluster needs CNI for pod networking".to_string()),
                },
                Concept {
                    title: "Install CNI plugin (Flannel)".to_string(),
                    command: "kubectl apply -f https://raw.githubusercontent.com/flannel-io/flannel/master/Documentation/kube-flannel.yml".to_string(),
                    description: Some("Lightweight CNI alternative".to_string()),
                },
                Concept {
                    title: "Install CNI plugin (Weave)".to_string(),
                    command: "kubectl apply -f https://github.com/weaveworks/weave/releases/download/v2.8.1/weave-daemonset-k8s.yaml".to_string(),
                    description: Some("Simple CNI with built-in network policy support".to_string()),
                },
                Concept {
                    title: "Check cluster component status".to_string(),
                    command: r#"kubectl get nodes
kubectl get pods -n kube-system
kubectl cluster-info"#.to_string(),
                    description: Some("Verify cluster health after installation".to_string()),
                },
                Concept {
                    title: "View cluster configuration".to_string(),
                    command: "kubectl config view".to_string(),
                    description: None,
                },
                Concept {
                    title: "Reset cluster (remove node)".to_string(),
                    command: "sudo kubeadm reset".to_string(),
                    description: Some("Clean up kubeadm installation on node".to_string()),
                },
            ],
        },
        Category {
            name: "🔧 Cluster Maintenance & Upgrades".to_string(),
            concepts: vec![
                Concept {
                    title: "Check kubeadm upgrade plan".to_string(),
                    command: "kubeadm upgrade plan".to_string(),
                    description: Some("⚡ EXAM TIP: See available versions before upgrading".to_string()),
                },
                Concept {
                    title: "Upgrade control plane (first master)".to_string(),
                    command: r#"# 1. Upgrade kubeadm
apt-mark unhold kubeadm && apt-get update && apt-get install -y kubeadm=1.34.0-00 && apt-mark hold kubeadm

# 2. Verify upgrade plan
kubeadm upgrade plan

# 3. Apply upgrade
sudo kubeadm upgrade apply v1.34.0

# 4. Upgrade kubelet and kubectl
apt-mark unhold kubelet kubectl && apt-get update && apt-get install -y kubelet=1.34.0-00 kubectl=1.34.0-00 && apt-mark hold kubelet kubectl

# 5. Restart kubelet
sudo systemctl daemon-reload
sudo systemctl restart kubelet"#.to_string(),
                    description: Some("Complete control plane upgrade process".to_string()),
                },
                Concept {
                    title: "Upgrade additional control plane nodes".to_string(),
                    command: r#"# 1. Upgrade kubeadm
apt-mark unhold kubeadm && apt-get update && apt-get install -y kubeadm=1.34.0-00 && apt-mark hold kubeadm

# 2. Apply upgrade
sudo kubeadm upgrade node

# 3. Upgrade kubelet and kubectl
apt-mark unhold kubelet kubectl && apt-get update && apt-get install -y kubelet=1.34.0-00 kubectl=1.34.0-00 && apt-mark hold kubelet kubectl

# 4. Restart kubelet
sudo systemctl daemon-reload
sudo systemctl restart kubelet"#.to_string(),
                    description: Some("Upgrade other control plane nodes after first".to_string()),
                },
                Concept {
                    title: "Upgrade worker node".to_string(),
                    command: r#"# On control plane: drain node
kubectl drain <node-name> --ignore-daemonsets

# On worker node:
# 1. Upgrade kubeadm
apt-mark unhold kubeadm && apt-get update && apt-get install -y kubeadm=1.34.0-00 && apt-mark hold kubeadm

# 2. Upgrade node
sudo kubeadm upgrade node

# 3. Upgrade kubelet and kubectl
apt-mark unhold kubelet kubectl && apt-get update && apt-get install -y kubelet=1.34.0-00 kubectl=1.34.0-00 && apt-mark hold kubelet kubectl

# 4. Restart kubelet
sudo systemctl daemon-reload
sudo systemctl restart kubelet

# On control plane: uncordon node
kubectl uncordon <node-name>"#.to_string(),
                    description: Some("⚡ EXAM TIP: Drain before upgrade, uncordon after".to_string()),
                },
                Concept {
                    title: "Drain node for maintenance".to_string(),
                    command: "kubectl drain <node-name> --ignore-daemonsets --delete-emptydir-data --force".to_string(),
                    description: Some("Safely evict pods before maintenance".to_string()),
                },
                Concept {
                    title: "Cordon node (prevent scheduling)".to_string(),
                    command: "kubectl cordon <node-name>".to_string(),
                    description: Some("Mark node as unschedulable".to_string()),
                },
                Concept {
                    title: "Uncordon node (allow scheduling)".to_string(),
                    command: "kubectl uncordon <node-name>".to_string(),
                    description: Some("Make node schedulable again".to_string()),
                },
            ],
        },
        Category {
            name: "💾 etcd Backup & Restore".to_string(),
            concepts: vec![
                Concept {
                    title: "Backup etcd cluster".to_string(),
                    command: r#"ETCDCTL_API=3 etcdctl snapshot save /backup/etcd-snapshot.db \
  --endpoints=https://127.0.0.1:2379 \
  --cacert=/etc/kubernetes/pki/etcd/ca.crt \
  --cert=/etc/kubernetes/pki/etcd/server.crt \
  --key=/etc/kubernetes/pki/etcd/server.key"#.to_string(),
                    description: Some("⚡ EXAM TIP: Critical skill - know cert paths!".to_string()),
                },
                Concept {
                    title: "Verify etcd snapshot".to_string(),
                    command: "ETCDCTL_API=3 etcdctl snapshot status /backup/etcd-snapshot.db --write-out=table".to_string(),
                    description: Some("Check snapshot integrity and details".to_string()),
                },
                Concept {
                    title: "Restore etcd from backup".to_string(),
                    command: r#"ETCDCTL_API=3 etcdctl snapshot restore /backup/etcd-snapshot.db \
  --data-dir=/var/lib/etcd-restore \
  --initial-cluster-token=etcd-cluster-1"#.to_string(),
                    description: Some("Restore to new data directory".to_string()),
                },
                Concept {
                    title: "Update etcd static pod manifest".to_string(),
                    command: r#"# Edit /etc/kubernetes/manifests/etcd.yaml
# Update volumes.hostPath.path to new data-dir:
volumes:
- hostPath:
    path: /var/lib/etcd-restore
    type: DirectoryOrCreate
  name: etcd-data"#.to_string(),
                    description: Some("Point etcd to restored data directory".to_string()),
                },
                Concept {
                    title: "Find etcd pod details".to_string(),
                    command: r#"kubectl describe pod etcd-master -n kube-system | grep -i listen
kubectl describe pod etcd-master -n kube-system | grep -i cert"#.to_string(),
                    description: Some("Get endpoints and certificate paths".to_string()),
                },
                Concept {
                    title: "Check etcd cluster health".to_string(),
                    command: r#"ETCDCTL_API=3 etcdctl endpoint health \
  --endpoints=https://127.0.0.1:2379 \
  --cacert=/etc/kubernetes/pki/etcd/ca.crt \
  --cert=/etc/kubernetes/pki/etcd/server.crt \
  --key=/etc/kubernetes/pki/etcd/server.key"#.to_string(),
                    description: Some("Verify etcd cluster is healthy".to_string()),
                },
                Concept {
                    title: "List etcd members".to_string(),
                    command: r#"ETCDCTL_API=3 etcdctl member list \
  --endpoints=https://127.0.0.1:2379 \
  --cacert=/etc/kubernetes/pki/etcd/ca.crt \
  --cert=/etc/kubernetes/pki/etcd/server.crt \
  --key=/etc/kubernetes/pki/etcd/server.key"#.to_string(),
                    description: Some("Show all etcd cluster members".to_string()),
                },
            ],
        },
        Category {
            name: "🔐 Certificate Management".to_string(),
            concepts: vec![
                Concept {
                    title: "Check certificate expiration".to_string(),
                    command: "kubeadm certs check-expiration".to_string(),
                    description: Some("⚡ EXAM TIP: First step in certificate troubleshooting".to_string()),
                },
                Concept {
                    title: "Renew all certificates".to_string(),
                    command: "kubeadm certs renew all".to_string(),
                    description: Some("Renew all Kubernetes certificates at once".to_string()),
                },
                Concept {
                    title: "Renew specific certificate".to_string(),
                    command: r#"kubeadm certs renew apiserver
kubeadm certs renew apiserver-kubelet-client
kubeadm certs renew front-proxy-client"#.to_string(),
                    description: Some("Renew individual component certificates".to_string()),
                },
                Concept {
                    title: "View certificate details".to_string(),
                    command: r#"openssl x509 -in /etc/kubernetes/pki/apiserver.crt -text -noout
openssl x509 -in /etc/kubernetes/pki/apiserver.crt -text -noout | grep -i validity"#.to_string(),
                    description: Some("Inspect certificate expiration dates".to_string()),
                },
                Concept {
                    title: "Restart control plane after cert renewal".to_string(),
                    command: r#"# Static pods auto-restart, but ensure by moving manifests temporarily
sudo mv /etc/kubernetes/manifests/*.yaml /tmp/
# Wait a few seconds
sudo mv /tmp/*.yaml /etc/kubernetes/manifests/"#.to_string(),
                    description: Some("Force control plane pod restart".to_string()),
                },
                Concept {
                    title: "Create certificate signing request".to_string(),
                    command: r#"cat <<EOF | kubectl apply -f -
apiVersion: certificates.k8s.io/v1
kind: CertificateSigningRequest
metadata:
  name: john-developer
spec:
  request: $(cat john.csr | base64 | tr -d '\n')
  signerName: kubernetes.io/kube-apiserver-client
  usages:
  - client auth
EOF"#.to_string(),
                    description: Some("Request certificate for user authentication".to_string()),
                },
                Concept {
                    title: "Approve certificate signing request".to_string(),
                    command: r#"kubectl get csr
kubectl certificate approve john-developer"#.to_string(),
                    description: Some("Approve pending CSR".to_string()),
                },
                Concept {
                    title: "Get approved certificate".to_string(),
                    command: "kubectl get csr john-developer -o jsonpath='{.status.certificate}' | base64 -d > john.crt".to_string(),
                    description: Some("Extract approved certificate".to_string()),
                },
            ],
        },
        Category {
            name: "🚨 Troubleshooting Cluster Components".to_string(),
            concepts: vec![
                Concept {
                    title: "Check kubelet status".to_string(),
                    command: r#"systemctl status kubelet
sudo systemctl status kubelet"#.to_string(),
                    description: Some("⚡ EXAM TIP: First check when node is NotReady".to_string()),
                },
                Concept {
                    title: "View kubelet logs".to_string(),
                    command: r#"journalctl -u kubelet -f
journalctl -u kubelet --no-pager | tail -50"#.to_string(),
                    description: Some("Check recent kubelet errors".to_string()),
                },
                Concept {
                    title: "Restart kubelet service".to_string(),
                    command: r#"sudo systemctl daemon-reload
sudo systemctl restart kubelet
systemctl status kubelet"#.to_string(),
                    description: Some("Restart after config changes".to_string()),
                },
                Concept {
                    title: "Enable kubelet at boot".to_string(),
                    command: "sudo systemctl enable kubelet".to_string(),
                    description: None,
                },
                Concept {
                    title: "Check kubelet configuration".to_string(),
                    command: r#"cat /var/lib/kubelet/config.yaml
cat /etc/systemd/system/kubelet.service.d/10-kubeadm.conf"#.to_string(),
                    description: Some("View kubelet settings and service file".to_string()),
                },
                Concept {
                    title: "Check control plane pod logs".to_string(),
                    command: r#"kubectl logs -n kube-system kube-apiserver-<node>
kubectl logs -n kube-system kube-scheduler-<node>
kubectl logs -n kube-system kube-controller-manager-<node>
kubectl logs -n kube-system etcd-<node>"#.to_string(),
                    description: Some("View logs for static control plane pods".to_string()),
                },
                Concept {
                    title: "Check control plane pod status".to_string(),
                    command: r#"kubectl get pods -n kube-system
docker ps | grep kube
crictl ps | grep kube"#.to_string(),
                    description: Some("Verify control plane containers are running".to_string()),
                },
                Concept {
                    title: "View static pod manifests".to_string(),
                    command: r#"ls -la /etc/kubernetes/manifests/
cat /etc/kubernetes/manifests/kube-apiserver.yaml
cat /etc/kubernetes/manifests/etcd.yaml"#.to_string(),
                    description: Some("⚡ EXAM TIP: Edit these to fix control plane issues".to_string()),
                },
                Concept {
                    title: "Check node conditions".to_string(),
                    command: "kubectl describe node <node-name> | grep -i condition -A 10".to_string(),
                    description: Some("See memory/disk pressure, PID pressure, ready status".to_string()),
                },
                Concept {
                    title: "View all cluster events".to_string(),
                    command: r#"kubectl get events --all-namespaces --sort-by='.lastTimestamp'
kubectl get events -n kube-system"#.to_string(),
                    description: Some("Find recent cluster issues".to_string()),
                },
                Concept {
                    title: "Check container runtime".to_string(),
                    command: r#"systemctl status containerd
systemctl status docker
crictl ps
docker ps"#.to_string(),
                    description: Some("Verify container runtime is running".to_string()),
                },
                Concept {
                    title: "Check CoreDNS".to_string(),
                    command: r#"kubectl get pods -n kube-system -l k8s-app=kube-dns
kubectl logs -n kube-system -l k8s-app=kube-dns"#.to_string(),
                    description: Some("Troubleshoot DNS resolution issues".to_string()),
                },
                Concept {
                    title: "Test DNS resolution".to_string(),
                    command: r#"kubectl run test-dns --rm -it --image=busybox -- nslookup kubernetes.default
kubectl exec -it <pod> -- nslookup kubernetes.default"#.to_string(),
                    description: Some("Verify DNS is working from pods".to_string()),
                },
                Concept {
                    title: "Check kube-proxy".to_string(),
                    command: r#"kubectl get pods -n kube-system -l k8s-app=kube-proxy
kubectl logs -n kube-system -l k8s-app=kube-proxy"#.to_string(),
                    description: Some("Troubleshoot service connectivity issues".to_string()),
                },
                Concept {
                    title: "View API server audit logs".to_string(),
                    command: "cat /var/log/kube-apiserver-audit.log".to_string(),
                    description: Some("Check API server request history".to_string()),
                },
            ],
        },
        Category {
            name: "🌐 Networking & Services".to_string(),
            concepts: vec![
                Concept {
                    title: "View cluster network info".to_string(),
                    command: r#"kubectl cluster-info dump | grep -i cidr
kubectl get nodes -o jsonpath='{.items[*].spec.podCIDR}'"#.to_string(),
                    description: Some("See pod and service CIDR ranges".to_string()),
                },
                Concept {
                    title: "Check CNI plugin".to_string(),
                    command: r#"ls /etc/cni/net.d/
cat /etc/cni/net.d/10-calico.conflist"#.to_string(),
                    description: Some("View installed CNI configuration".to_string()),
                },
                Concept {
                    title: "View CNI pod logs".to_string(),
                    command: r#"kubectl logs -n kube-system -l k8s-app=calico-node
kubectl logs -n kube-system -l app=flannel"#.to_string(),
                    description: Some("Troubleshoot CNI issues".to_string()),
                },
                Concept {
                    title: "Check service endpoints".to_string(),
                    command: r#"kubectl get endpoints
kubectl get endpointslices
kubectl describe svc <service-name>"#.to_string(),
                    description: Some("⚡ EXAM TIP: Verify services have backing pods".to_string()),
                },
                Concept {
                    title: "View iptables rules (kube-proxy)".to_string(),
                    command: r#"sudo iptables -t nat -L -n | grep <service-name>
sudo iptables -t nat -L KUBE-SERVICES"#.to_string(),
                    description: Some("See service routing rules".to_string()),
                },
                Concept {
                    title: "Check kube-proxy mode".to_string(),
                    command: r#"kubectl logs -n kube-system <kube-proxy-pod> | grep -i mode
kubectl describe cm kube-proxy -n kube-system"#.to_string(),
                    description: Some("See if using iptables, ipvs, or userspace".to_string()),
                },
                Concept {
                    title: "View CoreDNS configuration".to_string(),
                    command: r#"kubectl get cm coredns -n kube-system -o yaml
kubectl describe cm coredns -n kube-system"#.to_string(),
                    description: Some("Check DNS server settings".to_string()),
                },
                Concept {
                    title: "Test pod-to-pod connectivity".to_string(),
                    command: r#"kubectl run test1 --rm -it --image=busybox -- ping <pod-ip>
kubectl exec <pod1> -- ping <pod2-ip>"#.to_string(),
                    description: Some("Verify CNI networking works".to_string()),
                },
                Concept {
                    title: "Test service connectivity".to_string(),
                    command: r#"kubectl run test --rm -it --image=busybox -- wget -O- <service-name>:<port>
kubectl run test --rm -it --image=alpine/curl -- curl http://<service-name>:<port>"#.to_string(),
                    description: Some("Test service from within cluster".to_string()),
                },
                Concept {
                    title: "Create NetworkPolicy - deny all ingress".to_string(),
                    command: r#"apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: deny-all-ingress
spec:
  podSelector: {}
  policyTypes:
  - Ingress"#.to_string(),
                    description: Some("⚡ EXAM TIP: Default deny policy".to_string()),
                },
                Concept {
                    title: "Check Ingress controller".to_string(),
                    command: r#"kubectl get pods -n ingress-nginx
kubectl logs -n ingress-nginx <ingress-controller-pod>"#.to_string(),
                    description: Some("Troubleshoot ingress issues".to_string()),
                },
            ],
        },
        Category {
            name: "📅 Workloads & Scheduling".to_string(),
            concepts: vec![
                Concept {
                    title: "View node labels".to_string(),
                    command: "kubectl get nodes --show-labels".to_string(),
                    description: Some("See labels for node affinity rules".to_string()),
                },
                Concept {
                    title: "Label node".to_string(),
                    command: "kubectl label node <node-name> disktype=ssd".to_string(),
                    description: Some("Add label for scheduling".to_string()),
                },
                Concept {
                    title: "Taint node".to_string(),
                    command: r#"kubectl taint nodes <node-name> key=value:NoSchedule
kubectl taint nodes <node-name> key=value:NoExecute
kubectl taint nodes <node-name> key=value:PreferNoSchedule"#.to_string(),
                    description: Some("⚡ EXAM TIP: NoExecute evicts existing pods!".to_string()),
                },
                Concept {
                    title: "Remove taint".to_string(),
                    command: "kubectl taint nodes <node-name> key=value:NoSchedule-".to_string(),
                    description: Some("Trailing dash removes taint".to_string()),
                },
                Concept {
                    title: "Pod with node selector".to_string(),
                    command: r#"spec:
  nodeSelector:
    disktype: ssd"#.to_string(),
                    description: Some("Schedule pod on nodes with specific label".to_string()),
                },
                Concept {
                    title: "Pod with node affinity".to_string(),
                    command: r#"spec:
  affinity:
    nodeAffinity:
      requiredDuringSchedulingIgnoredDuringExecution:
        nodeSelectorTerms:
        - matchExpressions:
          - key: disktype
            operator: In
            values:
            - ssd"#.to_string(),
                    description: Some("More flexible than nodeSelector".to_string()),
                },
                Concept {
                    title: "Pod with toleration".to_string(),
                    command: r#"spec:
  tolerations:
  - key: "key"
    operator: "Equal"
    value: "value"
    effect: "NoSchedule""#.to_string(),
                    description: Some("Allow pod on tainted nodes".to_string()),
                },
                Concept {
                    title: "Create static pod".to_string(),
                    command: r#"# Place manifest in static pod directory:
/etc/kubernetes/manifests/static-pod.yaml

# kubelet automatically starts it"#.to_string(),
                    description: Some("⚡ EXAM TIP: Static pods for control plane".to_string()),
                },
                Concept {
                    title: "Find static pod path".to_string(),
                    command: r#"grep -i staticpod /var/lib/kubelet/config.yaml
ps aux | grep kubelet | grep -i static"#.to_string(),
                    description: Some("Locate staticPodPath on node".to_string()),
                },
                Concept {
                    title: "Create DaemonSet manifest".to_string(),
                    command: r#"apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: monitoring-agent
spec:
  selector:
    matchLabels:
      name: monitoring-agent
  template:
    metadata:
      labels:
        name: monitoring-agent
    spec:
      containers:
      - name: agent
        image: monitoring-agent:v1"#.to_string(),
                    description: Some("Runs one pod per node".to_string()),
                },
                Concept {
                    title: "View scheduler logs".to_string(),
                    command: r#"kubectl logs -n kube-system kube-scheduler-<master>
kubectl get events | grep -i schedule"#.to_string(),
                    description: Some("Debug scheduling issues".to_string()),
                },
                Concept {
                    title: "Check why pod is pending".to_string(),
                    command: r#"kubectl describe pod <pod-name>
kubectl get events --field-selector involvedObject.name=<pod-name>"#.to_string(),
                    description: Some("See scheduler decision reasons".to_string()),
                },
            ],
        },
        Category {
            name: "💽 Storage".to_string(),
            concepts: vec![
                Concept {
                    title: "Create StorageClass".to_string(),
                    command: r#"apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata:
  name: fast-storage
provisioner: kubernetes.io/aws-ebs
parameters:
  type: gp3
reclaimPolicy: Retain
allowVolumeExpansion: true
volumeBindingMode: WaitForFirstConsumer"#.to_string(),
                    description: Some("⚡ EXAM TIP: WaitForFirstConsumer for topology awareness".to_string()),
                },
                Concept {
                    title: "List storage classes".to_string(),
                    command: r#"kubectl get sc
kubectl describe sc <storage-class-name>"#.to_string(),
                    description: None,
                },
                Concept {
                    title: "Set default storage class".to_string(),
                    command: r#"kubectl patch storageclass <storage-class-name> \
  -p '{"metadata": {"annotations":{"storageclass.kubernetes.io/is-default-class":"true"}}}'

# Remove default from another SC
kubectl patch storageclass <old-default> \
  -p '{"metadata": {"annotations":{"storageclass.kubernetes.io/is-default-class":"false"}}}'"#.to_string(),
                    description: Some("Set which SC is used by default".to_string()),
                },
                Concept {
                    title: "Create PersistentVolume".to_string(),
                    command: r#"apiVersion: v1
kind: PersistentVolume
metadata:
  name: pv-manual
spec:
  capacity:
    storage: 10Gi
  accessModes:
    - ReadWriteOnce
  persistentVolumeReclaimPolicy: Retain
  storageClassName: manual
  hostPath:
    path: "/mnt/data""#.to_string(),
                    description: Some("Manually provisioned PV".to_string()),
                },
                Concept {
                    title: "Create PVC with StorageClass".to_string(),
                    command: r#"apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: my-pvc
spec:
  storageClassName: fast-storage
  accessModes:
    - ReadWriteOnce
  resources:
    requests:
      storage: 5Gi"#.to_string(),
                    description: Some("Request storage from StorageClass".to_string()),
                },
                Concept {
                    title: "Check PV/PVC binding".to_string(),
                    command: r#"kubectl get pv
kubectl get pvc
kubectl describe pv <pv-name>
kubectl describe pvc <pvc-name>"#.to_string(),
                    description: Some("Verify binding and status".to_string()),
                },
                Concept {
                    title: "Expand PVC size".to_string(),
                    command: r#"# Edit PVC
kubectl edit pvc <pvc-name>
# Change spec.resources.requests.storage to larger value

# Or patch
kubectl patch pvc <pvc-name> -p '{"spec":{"resources":{"requests":{"storage":"10Gi"}}}}'
"#.to_string(),
                    description: Some("Requires allowVolumeExpansion: true in SC".to_string()),
                },
                Concept {
                    title: "View CSI drivers".to_string(),
                    command: r#"kubectl get csidrivers
kubectl get csinode"#.to_string(),
                    description: Some("See available storage drivers".to_string()),
                },
            ],
        },
        Category {
            name: "🔒 Security & RBAC".to_string(),
            concepts: vec![
                Concept {
                    title: "Create ServiceAccount".to_string(),
                    command: "kubectl create serviceaccount <sa-name>".to_string(),
                    description: None,
                },
                Concept {
                    title: "Create Role (namespace-scoped)".to_string(),
                    command: r#"kubectl create role pod-reader \
  --verb=get,list,watch \
  --resource=pods"#.to_string(),
                    description: Some("Permissions within namespace".to_string()),
                },
                Concept {
                    title: "Create ClusterRole (cluster-scoped)".to_string(),
                    command: r#"kubectl create clusterrole node-reader \
  --verb=get,list \
  --resource=nodes"#.to_string(),
                    description: Some("Cluster-wide permissions".to_string()),
                },
                Concept {
                    title: "Create RoleBinding".to_string(),
                    command: r#"kubectl create rolebinding pod-reader-binding \
  --role=pod-reader \
  --serviceaccount=default:<sa-name>"#.to_string(),
                    description: Some("Bind Role to ServiceAccount".to_string()),
                },
                Concept {
                    title: "Create ClusterRoleBinding".to_string(),
                    command: r#"kubectl create clusterrolebinding cluster-admin-binding \
  --clusterrole=cluster-admin \
  --user=admin@example.com"#.to_string(),
                    description: Some("Bind ClusterRole to user".to_string()),
                },
                Concept {
                    title: "Check user permissions".to_string(),
                    command: r#"kubectl auth can-i create pods
kubectl auth can-i delete nodes
kubectl auth can-i create pods --as <user>
kubectl auth can-i '*' '*' --all-namespaces"#.to_string(),
                    description: Some("⚡ EXAM TIP: Test RBAC configurations".to_string()),
                },
                Concept {
                    title: "View role bindings".to_string(),
                    command: r#"kubectl get rolebindings
kubectl get clusterrolebindings
kubectl describe rolebinding <binding-name>"#.to_string(),
                    description: Some("See who has what permissions".to_string()),
                },
                Concept {
                    title: "Create kubeconfig for user".to_string(),
                    command: r#"kubectl config set-credentials john \
  --client-certificate=john.crt \
  --client-key=john.key \
  --embed-certs=true

kubectl config set-context john-context \
  --cluster=kubernetes \
  --namespace=default \
  --user=john"#.to_string(),
                    description: Some("Setup user authentication".to_string()),
                },
                Concept {
                    title: "Pod with security context".to_string(),
                    command: r#"spec:
  securityContext:
    runAsUser: 1000
    runAsGroup: 3000
    fsGroup: 2000
  containers:
  - name: sec-ctx-demo
    image: busybox
    securityContext:
      allowPrivilegeEscalation: false
      capabilities:
        drop: ["ALL"]
      readOnlyRootFilesystem: true"#.to_string(),
                    description: Some("⚡ EXAM TIP: Security best practices".to_string()),
                },
                Concept {
                    title: "Create PodSecurityPolicy".to_string(),
                    command: r#"apiVersion: policy/v1beta1
kind: PodSecurityPolicy
metadata:
  name: restricted
spec:
  privileged: false
  allowPrivilegeEscalation: false
  requiredDropCapabilities:
    - ALL
  runAsUser:
    rule: MustRunAsNonRoot
  seLinux:
    rule: RunAsAny
  fsGroup:
    rule: RunAsAny
  volumes:
  - 'configMap'
  - 'emptyDir'
  - 'secret'"#.to_string(),
                    description: Some("Enforce security policies (deprecated in 1.25+)".to_string()),
                },
                Concept {
                    title: "View default ClusterRoles".to_string(),
                    command: r#"kubectl get clusterroles
kubectl describe clusterrole admin
kubectl describe clusterrole edit
kubectl describe clusterrole view"#.to_string(),
                    description: Some("Built-in roles for common tasks".to_string()),
                },
            ],
        },
        Category {
            name: "📊 Monitoring & Logging".to_string(),
            concepts: vec![
                Concept {
                    title: "View resource usage (requires metrics-server)".to_string(),
                    command: r#"kubectl top nodes
kubectl top pods
kubectl top pods --all-namespaces
kubectl top pods --containers"#.to_string(),
                    description: Some("⚡ EXAM TIP: Monitor CPU/memory usage".to_string()),
                },
                Concept {
                    title: "Install metrics-server".to_string(),
                    command: "kubectl apply -f https://github.com/kubernetes-sigs/metrics-server/releases/latest/download/components.yaml".to_string(),
                    description: Some("Required for kubectl top and HPA".to_string()),
                },
                Concept {
                    title: "Check metrics-server logs".to_string(),
                    command: r#"kubectl get pods -n kube-system -l k8s-app=metrics-server
kubectl logs -n kube-system -l k8s-app=metrics-server"#.to_string(),
                    description: Some("Troubleshoot metrics collection".to_string()),
                },
                Concept {
                    title: "View pod logs".to_string(),
                    command: r#"kubectl logs <pod-name>
kubectl logs <pod-name> -c <container-name>
kubectl logs <pod-name> --previous
kubectl logs <pod-name> --tail=50"#.to_string(),
                    description: Some("Check application logs".to_string()),
                },
                Concept {
                    title: "Stream logs in real-time".to_string(),
                    command: r#"kubectl logs -f <pod-name>
kubectl logs -f <pod-name> -c <container-name>"#.to_string(),
                    description: Some("Follow logs like tail -f".to_string()),
                },
                Concept {
                    title: "View logs from all containers in pod".to_string(),
                    command: "kubectl logs <pod-name> --all-containers=true".to_string(),
                    description: Some("Get logs from all containers".to_string()),
                },
                Concept {
                    title: "Get pod events".to_string(),
                    command: r#"kubectl get events --field-selector involvedObject.name=<pod-name>
kubectl get events --sort-by='.lastTimestamp'"#.to_string(),
                    description: Some("See pod lifecycle events".to_string()),
                },
                Concept {
                    title: "View node system logs".to_string(),
                    command: r#"journalctl -u kubelet
journalctl -u containerd
journalctl -u docker"#.to_string(),
                    description: Some("Check node-level logs".to_string()),
                },
                Concept {
                    title: "Check disk usage on nodes".to_string(),
                    command: r#"df -h
du -sh /var/lib/containerd
du -sh /var/lib/docker"#.to_string(),
                    description: Some("Troubleshoot disk pressure".to_string()),
                },
            ],
        },
        Category {
            name: "🎯 Advanced Admin Tasks".to_string(),
            concepts: vec![
                Concept {
                    title: "Run commands on nodes via SSH".to_string(),
                    command: r#"ssh user@node-ip
# Or from control plane
kubectl debug node/<node-name> -it --image=ubuntu"#.to_string(),
                    description: Some("⚡ EXAM TIP: Access nodes for troubleshooting".to_string()),
                },
                Concept {
                    title: "View systemd service files".to_string(),
                    command: r#"systemctl cat kubelet
systemctl cat containerd
systemctl cat docker"#.to_string(),
                    description: Some("See service configuration".to_string()),
                },
                Concept {
                    title: "Reload systemd after config changes".to_string(),
                    command: "sudo systemctl daemon-reload".to_string(),
                    description: Some("Apply service file changes".to_string()),
                },
                Concept {
                    title: "View running containers".to_string(),
                    command: r#"crictl ps
crictl images
docker ps
docker images"#.to_string(),
                    description: Some("List containers on node".to_string()),
                },
                Concept {
                    title: "View container logs on node".to_string(),
                    command: r#"crictl logs <container-id>
docker logs <container-id>"#.to_string(),
                    description: Some("Direct container log access".to_string()),
                },
                Concept {
                    title: "Exec into container on node".to_string(),
                    command: r#"crictl exec -it <container-id> sh
docker exec -it <container-id> sh"#.to_string(),
                    description: Some("Debug container directly".to_string()),
                },
                Concept {
                    title: "Check API server availability".to_string(),
                    command: r#"curl -k https://localhost:6443/healthz
curl -k https://localhost:6443/version"#.to_string(),
                    description: Some("Test API server health".to_string()),
                },
                Concept {
                    title: "View cluster info".to_string(),
                    command: r#"kubectl cluster-info
kubectl cluster-info dump"#.to_string(),
                    description: Some("Get cluster details for troubleshooting".to_string()),
                },
                Concept {
                    title: "Create high availability control plane".to_string(),
                    command: r#"# First control plane
kubeadm init --control-plane-endpoint "LOAD_BALANCER_DNS:6443" --upload-certs

# Additional control planes
kubeadm join LOAD_BALANCER_DNS:6443 --token <token> \
  --discovery-token-ca-cert-hash sha256:<hash> \
  --control-plane --certificate-key <cert-key>"#.to_string(),
                    description: Some("⚡ EXAM TIP: HA cluster setup".to_string()),
                },
                Concept {
                    title: "View API resources and versions".to_string(),
                    command: r#"kubectl api-resources
kubectl api-versions
kubectl api-resources --verbs=list,get"#.to_string(),
                    description: Some("See available resources and versions".to_string()),
                },
                Concept {
                    title: "Explain resource schema".to_string(),
                    command: r#"kubectl explain pod
kubectl explain pod.spec
kubectl explain deployment.spec --recursive"#.to_string(),
                    description: Some("View resource field documentation".to_string()),
                },
                Concept {
                    title: "Force delete pod".to_string(),
                    command: "kubectl delete pod <pod-name> --grace-period=0 --force".to_string(),
                    description: Some("Remove stuck pod immediately".to_string()),
                },
                Concept {
                    title: "Backup cluster resources".to_string(),
                    command: r#"kubectl get all --all-namespaces -o yaml > all-resources.yaml
kubectl get all -n <namespace> -o yaml > namespace-backup.yaml"#.to_string(),
                    description: Some("Export all resources to file".to_string()),
                },
            ],
        },
    ]
}
