{{- define "dashing.name" -}}
{{- .Chart.Name -}}
{{- end -}}

{{- define "dashing.fullname" -}}
{{- printf "%s-%s" .Release.Name (include "dashing.name" .) | trunc 63 | trimSuffix "-" -}}
{{- end -}}

{{- define "dashing.selectorLabels" -}}
app.kubernetes.io/name: {{ include "dashing.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
{{- end -}}

{{/*
  All standard labels, including selector labels.
  Used on metadata.labels for all resources.
*/}}
{{- define "dashing.labels" -}}
helm.sh/chart: {{ printf "%s-%s" .Chart.Name .Chart.Version | replace "+" "_" | trunc 63 | trimSuffix "-" }}
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{ include "dashing.selectorLabels" . }}
{{- end -}}
