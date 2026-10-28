{% if block.example %}```{{ block.language }}
{{ block.source }}
```

{% if block.response %}```text
{{ block.response }}
```

{% endif %}{% if block.body %}{{ block.body }}

{% endif %}{% else %}{% if block.admonition %}> **{{ block.title }}**
>
{% for line in block.lines %}> {{ line }}
{% endfor %}
{% else %}{% if block.visible %}{% if block.show-title %}**{{ block.title }}**

{% endif %}{{ block.body }}

{% endif %}{% endif %}{% endif %}