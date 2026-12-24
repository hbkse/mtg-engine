use crate::helpers::*;
use crate::ids::SYNOD_ARTIFICER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Synod Artificer: {X}, {T}: Tap X target noncreature artifacts.
// {X}, {T}: Untap X target noncreature artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNOD_ARTIFICER,
        "Synod Artificer",
        "{2}{U}",
        &["Vedalken", "Artificer"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(artifact().not_type(CardType::Creature)).exactly(Amount::X)],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("{X}, {T}: Tap X target noncreature artifacts."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(artifact().not_type(CardType::Creature)).exactly(Amount::X)],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{X}, {T}: Untap X target noncreature artifacts."),
    )
}
