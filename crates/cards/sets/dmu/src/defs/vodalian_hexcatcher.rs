use crate::helpers::*;
use crate::ids::VODALIAN_HEXCATCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vodalian Hexcatcher: Flash
// Other Merfolk you control get +1/+1.
// Sacrifice a Merfolk: Counter target noncreature spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_HEXCATCHER,
        "Vodalian Hexcatcher",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Merfolk")
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
            )],
            vec![TargetSpec::noncreature_spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text(
            "Sacrifice a Merfolk: Counter target noncreature spell unless its controller pays {1}.",
        ),
    )
}
