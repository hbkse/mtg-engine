use crate::helpers::*;
use crate::ids::SELVALA_EAGER_TRAILBLAZER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Selvala, Eager Trailblazer: Vigilance
// Whenever you cast a creature spell, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// {T}: Choose a color. Add one mana of that color for each different power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELVALA_EAGER_TRAILBLAZER,
        "Selvala, Eager Trailblazer",
        "{2}{G}{W}",
        &["Elf", "Scout"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            create_mercenary(Amount::Fixed(1)),
        )
        .with_text("Whenever you cast a creature spell, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
    )
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::ChoiceCounted {
        options: ANY_COLOR.to_vec(),
        count: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
    })))
}
