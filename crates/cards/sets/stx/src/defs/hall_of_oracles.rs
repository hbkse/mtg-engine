use crate::helpers::*;
use crate::ids::HALL_OF_ORACLES;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Hall of Oracles: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {T}: Put a +1/+1 counter on target creature. Activate only as a sorcery and only if you've cast an instant or sorcery spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALL_OF_ORACLES, "Hall of Oracles")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                plus_one(Objects::Target(0), 1),
                true,
                false,
                Some(Condition::happened_this_turn(EventFilter::cast(
                    Who::You,
                    instant_or_sorcery_spell(),
                ))),
            )
            .with_text("{T}: Put a +1/+1 counter on target creature. Activate only as a sorcery and only if you've cast an instant or sorcery spell this turn."),
        )
}
