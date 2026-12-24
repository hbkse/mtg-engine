use crate::helpers::*;
use crate::ids::STAFF_OF_DOMINATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Staff of Domination: {1}: Untap this artifact.
// {2}, {T}: You gain 1 life.
// {3}, {T}: Untap target creature.
// {4}, {T}: Tap target creature.
// {5}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAFF_OF_DOMINATION, "Staff of Domination", "{3}")
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::Untap(Objects::This))
                .with_text("{1}: Untap this artifact."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{2}, {T}: You gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Untap target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{4}, {T}: Tap target creature."),
        )
        .with_ability(
            Ability::activated(vec![mana("{5}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{5}, {T}: Draw a card."),
        )
}
