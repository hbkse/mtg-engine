use crate::helpers::tap_mana_ability;
use crate::ids::NARDOLE_RESOURCEFUL_CYBORG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Nardole, Resourceful Cyborg: {T}: Add {U} for each counter on Nardole. Spend this mana only to cast noncreature spells.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NARDOLE_RESOURCEFUL_CYBORG,
        "Nardole, Resourceful Cyborg",
        "{1}{U}",
        &["Scientist"],
        1,
        2,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: vec![ManaType::Blue],
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::TotalCounters,
            },
        },
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().not_type(CardType::Creature)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(Ability::undying())
    .with_keywords(&[Keyword::DoctorsCompanion])
}
