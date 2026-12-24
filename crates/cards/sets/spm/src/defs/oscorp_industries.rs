use crate::ids::OSCORP_INDUSTRIES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Oscorp Industries: This land enters tapped.
// When this land enters from a graveyard, you lose 2 life.
// {T}: Add {U}, {B}, or {R}.
// Mayhem (You may play this card from your graveyard if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::land(OSCORP_INDUSTRIES, "Oscorp Industries")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::enters(ObjectFilter::attached_self()).from(FilterZone::Graveyard),
                ),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("When this land enters from a graveyard, you lose 2 life."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
        ]))
        .with_ability(Ability::mayhem_without_cost())
}
