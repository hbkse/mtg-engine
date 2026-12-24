use crate::helpers::*;
use crate::ids::FAVOR_OF_JUKAI;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Favor of Jukai: Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets +3/+3 and has reach.
// Channel — {1}{G}, Discard this card: Target creature gets +3/+3 and gains reach until end of turn.
pub fn card() -> CardDefinition {
    let is_creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    CardDefinition::aura(
        FAVOR_OF_JUKAI,
        "Favor of Jukai",
        "{3}{G}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Reach)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::DiscardThis],
            vec![TargetSpec::creature()],
            pump_and_grant(0, 3, 3, Reach),
        )
        .with_text("Channel — {1}{G}, Discard this card: Target creature gets +3/+3 and gains reach until end of turn."),
    )
}
