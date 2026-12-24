use crate::helpers::lose;
use crate::ids::REAPERS_TALISMAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reaper's Talisman: Whenever equipped creature attacks, it gains deathtouch until end of turn.
// Whenever equipped creature attacks alone, defending player loses 2 life and you gain 2 life.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(REAPERS_TALISMAN, "Reaper's Talisman", "{B}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
            )
            .with_text("Whenever equipped creature attacks, it gains deathtouch until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![lose(2, PlayerRef::DefendingPlayer), Effect::gain_life(2)]),
            )
            .with_text("Whenever equipped creature attacks alone, defending player loses 2 life and you gain 2 life."),
        )
}
