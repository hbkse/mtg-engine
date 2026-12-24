use crate::ids::SHARED_FATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Shared Fate: If a player would draw a card, that player exiles the top card of one of their opponents' libraries face down instead.
// Each player may look at cards they exiled with this enchantment, and they may play lands and cast spells from among those cards.
pub fn card() -> CardDefinition {
    // Rule 607.2a: the cards a player exiled with it each came from the other
    // player's library (two players).
    let theirs = || {
        ObjectFilter::card_in_exile()
            .exiled_with_source()
            .opponent_controls()
    };
    CardDefinition::enchantment(SHARED_FATE, "Shared Fate", "{4}{U}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::Any,
                condition: None,
                already_drawn: 0,
            },
            // Two players: the opponent of the player who would draw.
            instead: Instead::Effect(Box::new(Effect::ExileFaceDownWithSource(
                Objects::TopOfLibrary {
                    of: PlayerRef::EachOtherThanThatPlayer,
                    count: Box::new(Amount::Fixed(1)),
                },
            ))),
        }))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::MayLookAt(theirs())),
        }))
        .with_ability(Ability::Static(StaticAbility::may_play(
            theirs().for_any_player(),
        )))
}
