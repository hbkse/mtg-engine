use crate::helpers::*;
use crate::ids::PLANET_KILLER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Planet Killer: Flying, indestructible
// This creature attacks each combat if able.
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it for each land that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLANET_KILLER, "Planet Killer", "{8}", &["Construct"], 9, 9)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Indestructible])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .triggering_player_controls(),
                    ),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on it for each land that player controls."),
        )
}
