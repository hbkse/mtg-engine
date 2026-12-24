use crate::ids::MOONSHAE_PIXIE_PIXIE_DUST;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Moonshae Pixie: Flying
// When this creature enters, draw cards equal to the number of opponents who were dealt combat damage this turn.
// // Pixie Dust: Up to three target creatures gain flying until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOONSHAE_PIXIE_PIXIE_DUST, "Moonshae Pixie", "{3}{U}", &["Faerie"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::happened_this_turn(
                        EventFilter::player_dealt_damage(Who::Any, Some(true))
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    )),
                },
            })
            .with_text("When this creature enters, draw cards equal to the number of opponents who were dealt combat damage this turn."),
        )
        .with_adventure(
            CardDefinition::instant(MOONSHAE_PIXIE_PIXIE_DUST, "Pixie Dust", "{1}{U}")
                .with_subtypes(&["Adventure"])
                .spell(
                    vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
                    Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
                ),
        )
}
