# {{ title }}

{% for record in records %}## {% if record.number %}{{ record.number }}. {% endif %}{{ record.title }}

{% if record.summary %}{{ record.summary }}

{% endif %}{% for block in record.blocks %}{% include 'block.md' %}{% endfor %}{% for section in record.sections %}{{ section.heading }} {{ section.title }}

{% for block in section.blocks %}{% include 'block.md' %}{% endfor %}{% endfor %}{% endfor %}