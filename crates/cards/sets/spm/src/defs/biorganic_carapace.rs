use crate::helpers::*;
use crate::ids::BIORGANIC_CARAPACE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Biorganic Carapace: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+2 and has "Whenever this creature deals combat damage to a player, draw a card for each modified creature you control." (Equipment, Auras you control, and counters are modifications.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BIORGANIC_CARAPACE, "Biorganic Carapace", "{2}{W}{U}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: count(creatures_you_control().modified(true)),
                    },
                )
                .with_text("Whenever this creature deals combat damage to a player, draw a card for each modified creature you control."),
            ),
        }))
}
