use crate::helpers::*;
use crate::ids::DOORS_OF_DURIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Doors of Durin: Whenever you attack, scry 2, then you may reveal the top card of your library. If a creature card is revealed this way, put it onto the battlefield tapped and attacking. Until your next turn, it gains trample if you control a Dwarf and hexproof if you control an Elf.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // Rule 608.2h: whether you control one is seen as this resolves, the
    // creature just put onto the battlefield included.
    let gains_if = |subtype: &str, keyword: Keyword| {
        Effect::when(
            you_control_one(ObjectFilter::permanent().subtype(subtype)),
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                Objects::named("entered"),
                keyword,
            ))),
        )
    };
    CardDefinition::artifact(DOORS_OF_DURIN, "Doors of Durin", "{3}{R}{G}")
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::scry(2),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library()
                                    .with_type(CardType::Creature),
                            },
                            Effect::seq(vec![
                                Effect::PutOntoBattlefield {
                                    what: top(),
                                    owner_controls: false,
                                    tapped: true,
                                    counters: vec![],
                                    under: None,
                                    attached_to: None,
                                }
                                .named("entered"),
                                // Rule 508.4: it was never declared as an
                                // attacker.
                                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                                gains_if("Dwarf", Keyword::Trample),
                                gains_if("Elf", Keyword::Hexproof),
                            ]),
                        ),
                    ])),
                },
            ]),
        )
        .with_text("Whenever you attack, scry 2, then you may reveal the top card of your library. If a creature card is revealed this way, put it onto the battlefield tapped and attacking. Until your next turn, it gains trample if you control a Dwarf and hexproof if you control an Elf."),
    )
}
