{% if block.title %}**{{ block.title }}**

{% endif %}{% if block.entry %}Entry: `{{ block.entry }}`

{% endif %}{% if block.files %}{% for file in block.files %}**{{ file.path }}**

{{ file.fence }}{{ file.language }}
{{ file.source }}
{{ file.fence }}

{% endfor %}{% else %}{{ block.fence }}{{ block.language }}
{{ block.source }}
{{ block.fence }}

{% endif %}{% if block.shown %}**Expected {{ block.response-kind }} response**

{{ block.response-fence }}{{ block.response-language }}
{{ block.response }}
{{ block.response-fence }}

{% endif %}{% if block.on-run %}<details><summary>Expected {{ block.response-kind }} response (on run)</summary>

{{ block.response-fence }}{{ block.response-language }}
{{ block.response }}
{{ block.response-fence }}

</details>

{% endif %}{% if block.diagnostic %}Expected diagnostic: `{{ block.diagnostic }}`

{% endif %}{% if block.body %}{{ block.body }}

{% endif %}{% if block.annotations %}**Source annotations**

{% for annotation in block.annotations %}<a id="{{ annotation.id|escape }}"></a>
- {% if annotation.file %}`{{ annotation.file }}`, {% endif %}lines {{ annotation.start }}–{{ annotation.end }}: {{ annotation.body }}
{% endfor %}
{% endif %}