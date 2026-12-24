use crate::helpers::*;
use crate::ids::LOKI_LORD_OF_MISRULE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Loki, Lord of Misrule: {U}, {T}: Choose target creature you control. Each creature you control other than the chosen creature becomes a copy of that creature until end of turn, except it isn't legendary. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOKI_LORD_OF_MISRULE, "Loki, Lord of Misrule", "{3}{U}", &["God", "Sorcerer", "Villain"], 3, 4)
.legendary()
.with_ability(Ability::activated_sorcery(
    vec![mana("{U}"), Cost::Tap],
    vec![TargetSpec::object(creatures_you_control())],
    Effect::BecomeCopy {
        what: Objects::Matching(creatures_you_control().other_than_target(0)),
        of: Objects::Target(0),
        except: CopyExceptions { not_legendary: true, ..Default::default() },
        keep_this_ability: false,
        until_end_of_turn: true,
    },
).with_text("{U}, {T}: Choose target creature you control. Each creature you control other than the chosen creature becomes a copy of that creature until end of turn, except it isn't legendary. Activate only as a sorcery."))
}
