# {{ title }}

{% if navigation %}## Contents

{% for node in navigation %}{% include 'navigation.md' %}{% endfor %}
{% endif %}

{% for record in records %}<a id="{{ record.id|escape }}"></a>
## {% if record.number %}{{ record.number }}. {% endif %}{% if record.code-title %}`{{ record.title }}`{% else %}{{ record.title }}{% endif %}
{% if record.groups %}Breadcrumb: {{ title }} / {% for group in record.groups %}{{ group }} / {% endfor %}{{ record.title }}

{% endif %}{% if record.has-neighbors %}{% if record.previous-url %}[Previous: {{ record.previous-title }}]({{ record.previous-url }}) {% endif %}{% if record.next-url %}[Next: {{ record.next-title }}]({{ record.next-url }}){% endif %}

{% endif %}

{% for item in record.metadata %}- **{{ item.name }}:** {{ item.value }}
{% endfor %}{% if record.metadata %}
{% endif %}{% if record.tags %}Tags: {% for tag in record.tags %}`{{ tag }}` {% endfor %}

{% endif %}{% if record.replacement %}Replacement: [{{ record.replacement-title }}]({{ record.replacement-url }})

{% endif %}{% if record.summary %}{{ record.summary }}

{% endif %}{% if record.surface.visible %}{% include 'surface.md' %}{% endif %}{% for section in record.security-sections %}<a id="{{ section.id|escape }}"></a>
{{ section.heading }} {{ section.title }}

{% for block in section.blocks %}{% include 'block.md' %}{% endfor %}{% endfor %}{% for block in record.blocks %}{% include 'block.md' %}{% endfor %}{% for section in record.sections %}<a id="{{ section.id|escape }}"></a>
{{ section.heading }} {{ section.title }}

{% for block in section.blocks %}{% include 'block.md' %}{% endfor %}{% endfor %}{% if record.related %}### See also

{% for target in record.related %}- [{{ target.title }}]({{ target.url }})
{% endfor %}
{% endif %}{% endfor %}