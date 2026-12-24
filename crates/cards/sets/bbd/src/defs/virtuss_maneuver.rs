use crate::ids::VIRTUSS_MANEUVER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Virtus's Maneuver: For each player, choose friend or foe. Each friend returns a creature card from their graveyard to their hand. Each foe sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIRTUSS_MANEUVER, "Virtus's Maneuver", "{2}{B}").spell(
        vec![],
        Effect::friend_or_foe(
            // Rule 101.4: chosen in turn order, then returned at the same time.
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachFriend,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .owned_by(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("returned"),
                Effect::ReturnToHand(Objects::named("returned")),
            ]),
            Effect::PlayerSacrifices {
                player: PlayerRef::EachFoe,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        ),
    )
}
