use crate::ids::GATHER_SPECIMENS;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gather Specimens: If a creature would enter the battlefield under an opponent's control this turn, it enters under your control instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GATHER_SPECIMENS, "Gather Specimens", "{3}{U}{U}{U}").spell(
        vec![],
        Effect::this_turn_only(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::creature().opponent_controls(),
            },
            instead: Instead::EntersUnderYourControl,
        }),
    )
}
