use crate::helpers::cost;
use crate::ids::LAZOTEP_CHANCELLOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Lazotep Chancellor: Whenever you discard a card, you may pay {1}. If you do, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZOTEP_CHANCELLOR,
        "Lazotep Chancellor",
        "{U}{B}",
        &["Zombie", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::amass_you("Zombie", 2))),
                otherwise: None,
            },
        )
        .with_text("Whenever you discard a card, you may pay {1}. If you do, amass Zombies 2."),
    )
}
