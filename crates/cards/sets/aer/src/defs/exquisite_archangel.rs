use crate::ids::EXQUISITE_ARCHANGEL;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::Flying, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Exquisite Archangel: Flying
// If you would lose the game, instead exile this creature and your life total becomes equal to your starting life total.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXQUISITE_ARCHANGEL,
        "Exquisite Archangel",
        "{5}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    // Rules 614.1a / 104.3: every way of losing the game; 119.5: the
    // life total becomes 20 by gaining or losing the difference.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LoseGame { who: Who::You },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::exile(Objects::This),
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::StartingLife,
            },
        ]))),
    }))
}
