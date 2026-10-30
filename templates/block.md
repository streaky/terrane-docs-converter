{% if block.page-break %}<div{% if block.id %} id="{{ block.id|escape }}"{% endif %} class="page-break" style="break-after: page; page-break-after: always" aria-hidden="true"></div>

{% endif %}
{% if block.standalone-anchor %}<a id="{{ block.id|escape }}"></a>
{% endif %}{% if block.example %}{% include 'example.md' %}{% endif %}{% if block.table %}{% include 'table.html' %}
{% endif %}{% if block.image %}{% include 'image.html' %}
{% endif %}{% if block.diagram %}![{{ block.alt }}]({{ block.asset }})
{% if block.title %}**{{ block.title }}**

{% endif %}{% if block.caption %}{{ block.caption }}

{% endif %}{% endif %}{% if block.entity-index %}{% include 'entity-index.html' %}
{% endif %}{% if block.rule %}**{{ block.level }}**{% if block.since %} (since {{ block.since }}){% endif %}

{{ block.body }}

{% endif %}{% if block.grammar %}{{ block.fence }}{{ block.notation }}
{{ block.source }}
{{ block.fence }}

{% endif %}{% if block.term %}**{{ block.title }}**

{{ block.body }}

{% endif %}{% if block.admonition %}> **{{ block.kind-label }}{% if block.title %}: {{ block.title }}{% endif %}**
>
{% for line in block.lines %}> {{ line }}
{% endfor %}
{% endif %}{% if block.exercise %}**Exercise {{ block.number }}{% if block.title %}: {{ block.title }}{% endif %}**

{{ block.body }}

{% endif %}{% if block.prose %}{% if block.title %}**{{ block.title }}**

{% endif %}{{ block.body }}

{% endif %}{% if block.evidence %}Evidence: {% for target in block.evidence %}`{{ target }}` {% endfor %}

{% endif %}