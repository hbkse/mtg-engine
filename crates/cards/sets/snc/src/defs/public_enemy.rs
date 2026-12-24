use crate::ids::PUBLIC_ENEMY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Public Enemy: Enchant creature
// All creatures attack enchanted creature's controller each combat if able.
// When enchanted creature dies, draw a card.
pub fn card() -> CardDefinition {
    // Rule 508.1d: one requirement, "attacks that player if able", obeyed
    // only by attacking that player (none when it can't attack them for
    // free). The player is relative to this Aura's controller, so one
    // static for each case of who controls the enchanted creature (two
    // players); the creatures it binds are the ones that can attack them.
    let requirement = |controller: ObjectFilter, attackers: ObjectFilter, who: Who| {
        Ability::as_long_as(
            Condition::Matches {
                what: Objects::Attached,
                filter: controller,
            },
            StaticAbility::Restriction {
                filter: attackers,
                restriction: Restriction::AttacksPlayerIfAble(who),
            },
        )
    };
    let mut card = CardDefinition::aura(
        PUBLIC_ENEMY,
        "Public Enemy",
        "{2}{U}",
        ObjectFilter::creature(),
    );
    card = card
        .with_ability(requirement(
            ObjectFilter::creature().you_control(),
            ObjectFilter::creature().opponent_controls(),
            Who::You,
        ))
        .with_ability(requirement(
            ObjectFilter::creature().opponent_controls(),
            ObjectFilter::creature().you_control(),
            Who::Opponent,
        ));
    card.with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::draw(1),
        )
        .with_text("When enchanted creature dies, draw a card."),
    )
}
