use crate::helpers::*;
use crate::ids::CROSSWAY_TROUBLEMAKERS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Crossway Troublemakers: Attacking Vampires you control have deathtouch and lifelink. Whenever a Vampire you control dies, you may pay 2 life. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSWAY_TROUBLEMAKERS,
        "Crossway Troublemakers",
        "{5}{B}",
        &["Vampire"],
        5,
        5,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Vampire")
            .attacking(),
        Deathtouch,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Vampire")
            .attacking(),
        Lifelink,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Vampire")),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::default(),
                    life: 2,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever a Vampire you control dies, you may pay 2 life. If you do, draw a card.",
        ),
    )
}
