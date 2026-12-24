use crate::helpers::*;
use crate::ids::MORIOK_RIGGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Moriok Rigger: Whenever an artifact is put into a graveyard from the battlefield, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORIOK_RIGGER, "Moriok Rigger", "{2}{B}", &["Human", "Rogue", "Rigger"], 2, 2)
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                FilterZone::Battlefield,
            ), vec![], Effect::Optional {
                effect: Box::new(plus_one_counter(Objects::This)),
            }).with_text("Whenever an artifact is put into a graveyard from the battlefield, you may put a +1/+1 counter on this creature."))
}
