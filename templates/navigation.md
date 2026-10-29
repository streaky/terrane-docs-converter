{% if node.leaf %}- {% if node.planned %}{{ node.number }}{% if node.number %}. {% endif %}{{ node.title }}{% else %}[{% if node.number %}{{ node.number }}. {% endif %}{{ node.title }}]({{ node.url }}){% endif %}
{% endif %}{% if node.group %}- **{{ node.title }}**
{% endif %}{% if node.close %}
{% endif %}