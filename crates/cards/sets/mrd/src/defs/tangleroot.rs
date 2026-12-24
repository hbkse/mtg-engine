use crate::ids::TANGLEROOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Tangleroot: Whenever a player casts a creature spell, that player adds {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TANGLEROOT, "Tangleroot", "{3}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::add_mana(ManaType::Green)),
            },
        )
        .with_text("Whenever a player casts a creature spell, that player adds {G}."),
    )
}
