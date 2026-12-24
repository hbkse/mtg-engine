use crate::ids::KING_NARFIS_BETRAYAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// King Narfi's Betrayal: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each player mills four cards. Then you may exile a creature or planeswalker card from each graveyard.
// II, III — Until end of turn, you may cast spells from among cards exiled with this Saga, and you may spend mana as though it were mana of any color to cast those spells.
pub fn card() -> CardDefinition {
    let graveyard_of_that_player = || {
        ObjectFilter::card_in_graveyard()
            .any_type(&[CardType::Creature, CardType::Planeswalker])
            .owned_by(ControllerFilter::ThatPlayer)
    };
    CardDefinition::saga(KING_NARFIS_BETRAYAL, "King Narfi's Betrayal", "{1}{U}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(4),
                    },
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: graveyard_of_that_player(),
                                count: Amount::Fixed(1),
                                add_to_chosen: false,
                                per_type: false,
                                up_to: true,
                                together: vec![],
                            }.named("chosen"),
                            Effect::ExileWithSource(Objects::named("chosen")),
                        ])),
                    },
                ]),
            )
            .with_text("I — Each player mills four cards. Then you may exile a creature or planeswalker card from each graveyard."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::MayPlay {
                    what: Objects::ExiledWithThis,
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: mtg_engine_core::effect::PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            )
            .with_text("II, III — Until end of turn, you may cast spells from among cards exiled with this Saga, and you may spend mana as though it were mana of any color to cast those spells."),
        )
}
