{% for item in record.surface.details %}- **{{ item.name }}:** `{{ item.value }}`
{% endfor %}{% for item in record.surface.relationships %}- **{{ item.name }}:** [{{ item.title }}]({{ item.url }})
{% endfor %}
{% for extra in record.surface.extras %}**{{ extra.name }}**

```json
{{ extra.value }}
```

{% endfor %}{% for signature in record.surface.signatures %}<a id="{{ signature.id|escape }}"></a>
```terrane
{{ signature.display }}
```

{% if signature.summary %}{{ signature.summary }}

{% endif %}{% if signature.parameters %}#### Parameters

{% for parameter in signature.parameters %}- `{{ parameter.name }}`: `{{ parameter.type }}` ({{ parameter.mode }}, {{ parameter.passing }}){% if parameter.default %}; default `{{ parameter.default }}`{% endif %}
{% if parameter.description %}  {{ parameter.description }}
{% endif %}{% endfor %}
{% endif %}#### Returns

`{{ signature.returns }}`

{% if signature.returns-description %}{{ signature.returns-description }}

{% endif %}{% if signature.throws %}#### Throws

{% for failure in signature.throws %}- `{{ failure.type }}`{% if failure.description %}: {{ failure.description }}{% endif %}
{% endfor %}
{% endif %}{% for item in signature.details %}- **{{ item.name }}:** {{ item.value }}
{% endfor %}{% if signature.ensures %}#### Ensures

{% for condition in signature.ensures %}- {{ condition }}
{% endfor %}
{% endif %}{% endfor %}