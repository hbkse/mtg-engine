use crate::ids::THE_GITROG_RAVENOUS_RIDE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// The Gitrog, Ravenous Ride: Trample, haste
// Whenever The Gitrog deals combat damage to a player, you may sacrifice a creature that saddled it this turn. If you do, draw X cards, then put up to X land cards from your hand onto the battlefield tapped, where X is the sacrificed creature's power.
// Saddle 1
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::named("paid"),
        what: Quantity::Power,
    };
    CardDefinition::creature(
        THE_GITROG_RAVENOUS_RIDE,
        "The Gitrog, Ravenous Ride",
        "{3}{B}{G}",
        &["Frog", "Horror", "Mount"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().saddled_source(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: power(),
                    },
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Land)
                            .you_own(),
                        count: power(),
                        add_to_chosen: false,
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
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever The Gitrog deals combat damage to a player, you may sacrifice a creature that saddled it this turn. If you do, draw X cards, then put up to X land cards from your hand onto the battlefield tapped, where X is the sacrificed creature's power."),
    )
    .with_ability(Ability::saddle(1))
}
