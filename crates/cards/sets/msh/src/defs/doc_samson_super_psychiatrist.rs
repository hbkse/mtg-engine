use crate::helpers::*;
use crate::ids::DOC_SAMSON_SUPER_PSYCHIATRIST;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Doc Samson, Super Psychiatrist: If you would put one or more counters on a permanent you control, put that many plus one of each of those kinds of counters on that permanent instead.
// {T}: Add X mana of any one color, where X is Doc Samson's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOC_SAMSON_SUPER_PSYCHIATRIST,
        "Doc Samson, Super Psychiatrist",
        "{4}{G}",
        &["Gamma", "Doctor", "Hero"],
        3,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(ObjectFilter::permanent().you_control(), None, Who::You),
        instead: Instead::plus(1),
    }))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        restriction: None,
        rider: None,
        persistent: false,
    }))
}
