use crate::helpers::*;
use crate::ids::HISOKAS_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ForAsLongAs;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hisoka's Guard: You may choose not to untap this creature during your untap step.
// {1}{U}, {T}: Target creature you control other than this creature has shroud for as long as this creature remains tapped. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HISOKAS_GUARD, "Hisoka's Guard", "{1}{U}", &["Human", "Wizard"], 1, 1)
.with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
.with_ability(Ability::activated(vec![mana("{1}{U}"), Cost::Tap], vec![TargetSpec::object(creatures_you_control().other())], Effect::ForAsLongAs {
    condition: ForAsLongAs::Matches { what: Objects::This, filter: ObjectFilter::permanent().tapped(true) },
    effect: Box::new(Effect::gain_keyword(Objects::Target(0), Keyword::Shroud)),
}).with_text("{1}{U}, {T}: Target creature you control other than this creature has shroud for as long as this creature remains tapped. (It can't be the target of spells or abilities.)"))
}
