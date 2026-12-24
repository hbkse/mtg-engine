use crate::helpers::*;
use crate::ids::HALL_OF_ECHOES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hall of Echoes: {T}: Add {C}. {5}: This land becomes a copy of target creature you control until end of turn. The "legend rule" doesn't apply to permanents you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALL_OF_ECHOES, "Hall of Echoes")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{5}")],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: Default::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                    Effect::this_turn_only(StaticAbility::LegendRuleDoesntApply {
                        filter: ObjectFilter::permanent().you_control(),
                    }),
                ]),
            )
            .with_text("{5}: This land becomes a copy of target creature you control until end of turn. The \"legend rule\" doesn't apply to permanents you control this turn."),
        )
}
