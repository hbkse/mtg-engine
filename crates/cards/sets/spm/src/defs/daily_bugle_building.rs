use crate::helpers::*;
use crate::ids::DAILY_BUGLE_BUILDING;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daily Bugle Building: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// Smear Campaign — {1}, {T}: Target legendary creature gains menace until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(DAILY_BUGLE_BUILDING, "Daily Bugle Building")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::gain_keyword(Objects::Target(0), Menace),
            )
            .with_text("Smear Campaign — {1}, {T}: Target legendary creature gains menace until end of turn. Activate only as a sorcery."),
        )
}
