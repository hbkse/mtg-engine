use crate::helpers::*;
use crate::ids::DALKOVAN_ENCAMPMENT;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Dalkovan Encampment: This land enters tapped unless you control a Swamp or a Mountain.
// {T}: Add {W}.
// {2}{W}, {T}: Whenever you attack this turn, create two 1/1 red Warrior creature tokens that are tapped and attacking. Sacrifice them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::land(DALKOVAN_ENCAMPMENT, "Dalkovan Encampment")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Swamp").subtype("Mountain"),
        )))
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}"), Cost::Tap],
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attack(Who::You, 1))),
                    Effect::mobilize(Amount::Fixed(2)),
                ),
            )
            .with_text("{2}{W}, {T}: Whenever you attack this turn, create two 1/1 red Warrior creature tokens that are tapped and attacking. Sacrifice them at the beginning of the next end step."),
        )
}
