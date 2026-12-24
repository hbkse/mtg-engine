use crate::helpers::*;
use crate::ids::ROBE_OF_THE_ARCHMAGI;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Robe of the Archmagi: Whenever equipped creature deals combat damage to a player, you draw that many cards.
// Equip {4}
// Equip Shaman, Warlock, or Wizard {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        ROBE_OF_THE_ARCHMAGI,
        "Robe of the Archmagi",
        "{2}{U}",
        "{4}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever equipped creature deals combat damage to a player, you draw that many cards.",
        ),
    )
    .with_ability(Ability::EquipQuality {
        cost: cost("{1}"),
        filter: ObjectFilter::creature().with(Predicate::Subtype(strings(&[
            "Shaman", "Warlock", "Wizard",
        ]))),
    })
}
