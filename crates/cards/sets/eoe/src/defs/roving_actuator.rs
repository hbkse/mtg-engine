use crate::helpers::*;
use crate::ids::ROVING_ACTUATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Roving Actuator: Void — When this creature enters, if a nonland permanent left the battlefield this turn or a spell was warped this turn, exile up to one target instant or sorcery card with mana value 2 or less from your graveyard. Copy it. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROVING_ACTUATOR,
        "Roving Actuator",
        "{3}{R}",
        &["Robot"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::void(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard().max_mana_value(2)).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::cast_copy_of(Objects::named("exiled"), true),
            ]),
        )
        .with_text("Void — When this creature enters, if a nonland permanent left the battlefield this turn or a spell was warped this turn, exile up to one target instant or sorcery card with mana value 2 or less from your graveyard. Copy it. You may cast the copy without paying its mana cost."),
    )
}
