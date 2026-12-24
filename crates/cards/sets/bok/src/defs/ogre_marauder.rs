use crate::ids::OGRE_MARAUDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Ogre Marauder: Whenever this creature attacks, it gains "this creature can't be blocked" until end of turn unless defending player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OGRE_MARAUDER, "Ogre Marauder", "{1}{B}{B}", &["Ogre", "Warrior"], 3, 1)
.with_ability(Ability::when_attacks(Effect::PayOrElse { payer: PlayerRef::DefendingPlayer, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::creature() }, then: None,
    otherwise: Some(Box::new(Effect::gain_ability(Objects::This, Ability::Static(StaticAbility::Restriction { filter: ObjectFilter::attached_self(), restriction: Restriction::CantBeBlocked })))) }).with_text("Whenever this creature attacks, it gains \"this creature can't be blocked\" until end of turn unless defending player sacrifices a creature of their choice."))
}
