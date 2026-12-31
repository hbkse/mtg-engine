use crate::ids::MOONMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Moonmist: Transform all Humans. Prevent all combat damage that would be dealt this turn by creatures other than Werewolves and Wolves. (Only double-faced cards can be transformed.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOONMIST, "Moonmist", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Transform(Objects::Matching(
                ObjectFilter::permanent().subtype("Human"),
            )),
            // Rules 615.1a / 611.2c: creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(
                    ObjectFilter::creature()
                        .not_subtype("Werewolf")
                        .not_subtype("Wolf"),
                ),
                amount: Default::default(),
                then: None,
            })]),
        ]),
    )
}
