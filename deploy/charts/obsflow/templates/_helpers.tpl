{{- define "obsflow.fullname" -}}
{{- if .Values.fullnameOverride }}
{{- .Values.fullnameOverride | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- $name := default .Chart.Name .Values.nameOverride }}
{{- if contains $name .Release.Name }}
{{- .Release.Name | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- printf "%s-%s" .Release.Name $name | trunc 63 | trimSuffix "-" }}
{{- end }}
{{- end }}
{{- end }}

{{- define "obsflow.name" -}}
{{- default .Chart.Name .Values.nameOverride }}
{{- end }}

{{- define "obsflow.labels" -}}
helm.sh/chart: {{ include "obsflow.name" . }}-{{ .Chart.Version | replace "+" "_" }}
{{ include "obsflow.selectorLabels" . }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end }}

{{- define "obsflow.selectorLabels" -}}
app.kubernetes.io/name: {{ include "obsflow.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
{{- end }}

{{- define "obsflow.serviceAccountName" -}}
{{- if .Values.serviceAccount.create }}
{{- default (include "obsflow.fullname" .) .Values.serviceAccount.name }}
{{- else }}
{{- default "default" .Values.serviceAccount.name }}
{{- end }}
{{- end }}