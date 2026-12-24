use crate::helpers::*;
use crate::ids::HELM_OF_KALDRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Helm of Kaldra: Equipped creature has first strike, trample, and haste.
// {1}: If you control Equipment named Helm of Kaldra, Sword of Kaldra, and Shield of Kaldra, create Kaldra, a legendary 4/4 colorless Avatar creature token. Attach those Equipment to it.
// Equip {2}
pub fn card() -> CardDefinition {
    let kaldra = |name: &str| equipment().you_control().named(name);
    CardDefinition::artifact(HELM_OF_KALDRA, "Helm of Kaldra", "{3}")
.with_subtypes(&["Equipment"])
.legendary()
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
.with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
.with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
.with_ability(Ability::activated(vec![mana("{1}")], vec![], Effect::when(
    Condition::All(vec![you_control_one(kaldra("Helm of Kaldra")), you_control_one(kaldra("Sword of Kaldra")), you_control_one(kaldra("Shield of Kaldra"))]),
    Effect::seq(vec![
        Effect::create_tokens(CardDefinition::creature_token("Kaldra", &[], &["Avatar"], 4, 4).legendary(), 1).named("kaldra"),
        Effect::Attach { what: Objects::Matching(equipment().any_of(vec![kaldra("Helm of Kaldra"), kaldra("Sword of Kaldra"), kaldra("Shield of Kaldra")])), to: Objects::named("kaldra") },
    ]),
)).with_text("{1}: If you control Equipment named Helm of Kaldra, Sword of Kaldra, and Shield of Kaldra, create Kaldra, a legendary 4/4 colorless Avatar creature token. Attach those Equipment to it."))
}
