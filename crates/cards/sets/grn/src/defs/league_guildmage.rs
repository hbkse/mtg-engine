use crate::helpers::*;
use crate::ids::LEAGUE_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// League Guildmage: {3}{U}, {T}: Draw a card.
// {X}{R}, {T}: Copy target instant or sorcery spell you control with mana value X. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAGUE_GUILDMAGE,
        "League Guildmage",
        "{U}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{U}"), Cost::Tap], vec![], Effect::draw(1))
            .with_text("{3}{U}, {T}: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{R}"), Cost::Tap],
            vec![TargetSpec::object(
                instant_or_sorcery_spell()
                    .you_control()
                    .mana_value_amount(Amount::X),
            )],
            Effect::copy_spell(0),
        )
        .with_text("{X}{R}, {T}: Copy target instant or sorcery spell you control with mana value X. You may choose new targets for the copy."),
    )
}
