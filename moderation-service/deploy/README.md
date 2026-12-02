# Orange deployment configuration

The reusable AWS, Docker, packaging and installation tooling lives in
[moderation/deploy](../../../moderation/deploy/README.md). This directory retains
Orange's [configuration](config.json), [live deployment history](live-deployment.md),
and [recorded vulnerability review](vulnerability-findings.md).

Orange uses `us-east-2`, service name `orange-moderation`, and `ella@orange.me`
as the SES sender and report recipient. The `ORANGE` environment prefix, existing
service paths, protocol identifiers, and retained state volume must stay stable.
The reusable runtime is built through this package's small Rust entry point.

From `/Users/ellamae/ramp`:

```sh
python3 moderation/deploy/package-source.py \
  --config orange/moderation-service/deploy/config.json \
  /tmp/orange-moderation-source.zip
```

Upload that archive to the existing private source bucket at
`source/orange-moderation.zip`. The packager preserves the current CodeBuild
bootstrap path, `moderation-service/deploy/buildspec.yml`; no CodeBuild setting
change is needed solely because the source moved.

For host installation, pass the same config to the shared generator:

```sh
python3 moderation/deploy/ssm-install.py \
  --config orange/moderation-service/deploy/config.json \
  --volume vol-REPLACE \
  --image ACCOUNT.dkr.ecr.us-east-2.amazonaws.com/REPOSITORY@sha256:DIGEST \
  --log-group RUNTIME_LOG_GROUP --output /tmp/orange-install-parameters.json
```

Both commands only create local files. They do not call AWS, start a service, or
send emails. Review the generated payload before executing it through SSM.
Never add `--initialize-new-state` when upgrading the existing installation.

If creating or updating infrastructure, use `moderation/deploy/infrastructure.json`
with these application parameters, along with the intended VPC and subnet:

```text
ServiceName=orange-moderation
DeploymentRegion=us-east-2
SenderEmail=ella@orange.me
RecipientEmail=ella@orange.me
SenderDomain=orange.me
BuildspecPath=moderation-service/deploy/buildspec.yml
```

Retain the existing state volume and moderation identity. Creating or changing
infrastructure is separate from moving the source and requires reviewing the
CloudFormation change set. The live deployment has not been changed by this refactor.
