use crate::helpers::*;
use crate::ids::EDRIC_SPYMASTER_OF_TREST;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Edric, Spymaster of Trest: Whenever a creature deals combat damage to one of your opponents, its controller may draw a card.
pub fn card() -> CardDefinition {
    let its_controller = || PlayerRef::ControllerOf(That::Triggering);
    CardDefinition::creature(EDRIC_SPYMASTER_OF_TREST, "Edric, Spymaster of Trest", "{1}{G}{U}", &["Elf", "Rogue"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature(),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::performed_by(
                    its_controller(),
                    may(Effect::DrawCards {
                        player: its_controller(),
                        count: Amount::Fixed(1),
                    }),
                ),
            )
            .with_text("Whenever a creature deals combat damage to one of your opponents, its controller may draw a card."),
        )
}
