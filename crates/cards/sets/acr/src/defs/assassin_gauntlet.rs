use crate::helpers::*;
use crate::ids::ASSASSIN_GAUNTLET;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assassin Gauntlet: When this Equipment enters, attach it to up to one target creature you control. Tap all creatures target opponent controls.
// Equipped creature gets +1/+1 and has "Whenever this creature deals combat damage to a player, draw a card, then discard a card."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ASSASSIN_GAUNTLET, "Assassin Gauntlet", "{2}{U}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::creature().you_control().optional(),
                    TargetSpec::opponent(),
                ],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::Tap(Objects::Matching(
                        ObjectFilter::creature().controlled_by_target(1),
                    )),
                ]),
            )
            .with_text("When this Equipment enters, attach it to up to one target creature you control. Tap all creatures target opponent controls."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    loot(),
                )
                .with_text("Whenever this creature deals combat damage to a player, draw a card, then discard a card."),
            ),
        }))
}
