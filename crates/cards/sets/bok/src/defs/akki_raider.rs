use crate::ids::AKKI_RAIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Akki Raider: Whenever a land is put into a graveyard from the battlefield, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKKI_RAIDER, "Akki Raider", "{1}{R}", &["Goblin", "Warrior"], 2, 1)
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(Land),
                FilterZone::Battlefield,
            ), vec![], Effect::pump_self(1, 0)).with_text("Whenever a land is put into a graveyard from the battlefield, this creature gets +1/+0 until end of turn."))
}
