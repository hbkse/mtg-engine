use crate::helpers::clue_draw;
use crate::ids::LEAD_PIPE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lead Pipe: Equipped creature gets +2/+0.
// Whenever equipped creature dies, each opponent loses 1 life.
// {2}, Sacrifice this Equipment: Draw a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LEAD_PIPE, "Lead Pipe", "{B}", "{2}")
        .with_subtypes(&["Clue", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever equipped creature dies, each opponent loses 1 life."),
        )
        .with_ability(clue_draw("Equipment"))
}
