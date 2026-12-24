use crate::helpers::*;
use crate::ids::ORIGIN_OF_SPIDER_MAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Origin of Spider-Man: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 2/1 green Spider creature token with reach.
// II — Put a +1/+1 counter on target creature you control. It becomes a legendary Spider Hero in addition to its other types.
// III — Target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ORIGIN_OF_SPIDER_MAN, "Origin of Spider-Man", "{1}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("spm", token_ids::SPIDER_2_1_GREEN), 1),
            )
            .with_text("I — Create a 2/1 green Spider creature token with reach."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_counter(0),
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_supertypes: vec![Supertype::Legendary],
                            add_subtypes: strings(&["Spider", "Hero"]),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("II — Put a +1/+1 counter on target creature you control. It becomes a legendary Spider Hero in addition to its other types."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().you_control()],
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            )
            .with_text("III — Target creature you control gains double strike until end of turn."),
        )
}
