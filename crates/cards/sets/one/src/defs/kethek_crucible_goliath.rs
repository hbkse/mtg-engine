use crate::helpers::*;
use crate::ids::KETHEK_CRUCIBLE_GOLIATH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, Quantity, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Kethek, Crucible Goliath: At the beginning of your end step, you may sacrifice another creature. If you do, reveal cards from the top of your library until you reveal a nonlegendary creature card with lesser mana value, put it onto the battlefield, then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KETHEK_CRUCIBLE_GOLIATH,
        "Kethek, Crucible Goliath",
        "{2}{B}{R}",
        &["Phyrexian", "Beast"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                // Rules 701.20a / 608.2h: lesser than the sacrificed
                // creature's mana value as it last existed.
                then: Some(Box::new(Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .not_supertype(Supertype::Legendary)
                        .max_mana_value_amount(Amount::Plus(
                            Box::new(Amount::Quantity {
                                of: Objects::named("paid"),
                                what: Quantity::ManaValue,
                            }),
                            -1,
                        )),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may sacrifice another creature. If you do, reveal cards from the top of your library until you reveal a nonlegendary creature card with lesser mana value, put it onto the battlefield, then put the rest on the bottom of your library in a random order."),
    )
}
