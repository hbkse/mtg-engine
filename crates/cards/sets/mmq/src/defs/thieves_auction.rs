use crate::helpers::*;
use crate::ids::THIEVES_AUCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Thieves' Auction: Exile all nontoken permanents. Starting with you, each player chooses one of the exiled cards and puts it onto the battlefield tapped under their control. Repeat this process until all cards exiled this way have been chosen.
pub fn card() -> CardDefinition {
    // Rules 303.4g / 400.4a: only a card that could be put onto the
    // battlefield can be chosen (the card's ruling: an Aura with nothing to
    // enchant stays exiled, and can be chosen later once it has).
    let left = |under| {
        ObjectFilter::card_in_exile()
            .exiled_with_source()
            .could_enter_battlefield(under)
    };
    CardDefinition::sorcery(THIEVES_AUCTION, "Thieves' Auction", "{4}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 607.2a: "exiled this way", linked to this spell.
            Effect::ExileWithSource(Objects::Matching(ObjectFilter::permanent().token(false))),
            // Rules 101.4 / 608.2c: in turn order (a sorcery: its caster is
            // the active player), one card each, until none is left.
            Effect::RepeatWhile {
                effect: Box::new(Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: left(ControllerFilter::ThatPlayer),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }
                        .named("chosen"),
                        // Rule 608.2c: that player puts it there.
                        Effect::performed_by(
                            PlayerRef::ThatPlayer,
                            Effect::PutOntoBattlefield {
                                what: Objects::named("chosen"),
                                owner_controls: false,
                                under: Some(PlayerRef::ThatPlayer),
                                attached_to: None,
                                tapped: true,
                                counters: vec![],
                            },
                        ),
                    ])),
                }),
                condition: Condition::AmountAtLeast {
                    amount: count(left(ControllerFilter::Any)),
                    n: 1,
                },
            },
        ]),
    )
}
