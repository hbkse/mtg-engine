use crate::helpers::*;
use crate::ids::EUMIDIAN_HATCHERY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Eumidian Hatchery: {T}, Pay 1 life: Add {B}. Put a hatchling counter on this land.
// When this land is put into a graveyard from the battlefield, for each hatchling counter on it, create a 1/1 black Insect creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::land(EUMIDIAN_HATCHERY, "Eumidian Hatchery")
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
                put_counters(Objects::This, named("hatchling"), 1),
            ]),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Graveyard)
                        .object(ObjectFilter::attached_self()),
                ),
                vec![],
                // Rule 603.10a: the counters it had as it left.
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("eoc", token_ids::INSECT_1_1_BLACK_FLYING),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("hatchling")),
                    },
                ),
            )
            .with_text("When this land is put into a graveyard from the battlefield, for each hatchling counter on it, create a 1/1 black Insect creature token with flying."),
        )
}
