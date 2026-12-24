use crate::helpers::*;
use crate::ids::TRESSERHORNS_LORD_RETURNED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Tresserhorn's Lord, Returned: Trample, indestructible
// When Tresserhorn's Lord enters, sacrifice him unless you sacrifice three creatures, pay 3 life, and have target opponent draw three cards.
// Whenever you sacrifice a creature, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRESSERHORNS_LORD_RETURNED,
        "Tresserhorn's Lord, Returned",
        "{2}{U}{B}{R}",
        &["Zombie", "Noble"],
        10,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            // Rule 118.12: "unless" a cost paid as the ability resolves, all of it or none.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::All(vec![
                    ResolutionCost::SacrificeSeveral {
                        filter: creatures_you_control(),
                        count: 3,
                    },
                    ResolutionCost::Mana {
                        mana: cost("{0}"),
                        life: 3,
                    },
                    ResolutionCost::Perform {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(3),
                        }),
                        payable: None,
                    },
                ]),
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("When Tresserhorn's Lord enters, sacrifice him unless you sacrifice three creatures, pay 3 life, and have target opponent draw three cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you sacrifice a creature, draw a card."),
    )
}
