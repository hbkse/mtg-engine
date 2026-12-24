use crate::ids::ARNI_METALBROW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Arni Metalbrow: Whenever a creature you control attacks or enters attacking, you may pay {1}{R}. If you do, you may put a creature card with mana value less than that creature's mana value from your hand onto the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::creature().you_control();
    CardDefinition::creature(
        ARNI_METALBROW,
        "Arni Metalbrow",
        "{2}{R}",
        &["Human", "Berserker"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 508.4: one put onto the battlefield attacking enters
            // attacking, but never "attacked".
            Trigger::AnyOf(vec![
                Trigger::attacks(yours()),
                Trigger::enters(yours().attacking()),
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{1}{R}").unwrap(),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    // "You may": choosing none puts nothing onto the
                    // battlefield. "That creature's mana value": its last
                    // known one if it left (rule 608.2h).
                    Effect::ChooseObjects {
                        add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Creature)
                            .max_mana_value_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::Triggering,
                                    what: Quantity::ManaValue,
                                }),
                                -1,
                            )),
                        count: Amount::Fixed(1),
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }.named("entered"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control attacks or enters attacking, you may pay {1}{R}. If you do, you may put a creature card with mana value less than that creature's mana value from your hand onto the battlefield tapped and attacking."),
    )
}
