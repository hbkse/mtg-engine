use crate::ids::ELDER_SPAWN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Elder Spawn: At the beginning of your upkeep, unless you sacrifice an Island, sacrifice this creature and it deals 6 damage to you.
// This creature can't be blocked by red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_SPAWN, "Elder Spawn", "{4}{U}{U}{U}", &["Spawn"], 6, 6)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent().subtype("Island").you_control(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        Effect::damage(6, PlayerRef::Controller),
                    ]))),
                },
            )
            .with_text("At the beginning of your upkeep, unless you sacrifice an Island, sacrifice this creature and it deals 6 damage to you."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Red)),
        }))
}
