use crate::ids::DROOLING_OGRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Drooling Ogre: Whenever a player casts an artifact spell, that player gains control of this creature. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROOLING_OGRE, "Drooling Ogre", "{1}{R}", &["Ogre"], 3, 3)
.with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell().with_type(CardType::Artifact)), vec![], Effect::GainControl { what: Objects::This, player: PlayerRef::Triggering, until_end_of_turn: false }).with_text("Whenever a player casts an artifact spell, that player gains control of this creature. (This effect lasts indefinitely.)"))
}
