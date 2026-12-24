use crate::ids::RESOUNDING_SCREAM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Resounding Scream: Target player discards a card at random.
// Cycling {5}{U}{B}{R} ({5}{U}{B}{R}, Discard this card: Draw a card.)
// When you cycle this card, target player discards two cards at random.
pub fn card() -> CardDefinition {
    let random = |n: i32| Effect::DiscardAtRandom {
        player: PlayerRef::Target(0),
        count: Amount::Fixed(n),
    };
    CardDefinition::sorcery(RESOUNDING_SCREAM, "Resounding Scream", "{2}{B}")
        .spell(vec![TargetSpec::player()], random(1))
        .with_ability(Ability::cycling("{5}{U}{B}{R}"))
        .with_ability(
            Ability::triggered(Trigger::CycleThis, vec![TargetSpec::player()], random(2))
                .with_text("When you cycle this card, target player discards two cards at random."),
        )
}
