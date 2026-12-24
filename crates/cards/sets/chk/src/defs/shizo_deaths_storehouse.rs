use crate::helpers::*;
use crate::ids::SHIZO_DEATHS_STOREHOUSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shizo, Death's Storehouse: {T}: Add {B}.
// {B}, {T}: Target legendary creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIZO_DEATHS_STOREHOUSE, "Shizo, Death's Storehouse")
.legendary()
.with_ability(Ability::tap_for_mana(Black))
.with_ability(Ability::activated(vec![mana("{B}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().supertype(Supertype::Legendary))], Effect::gain_keyword(Objects::Target(0), Keyword::Fear)).with_text("{B}, {T}: Target legendary creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)"))
}
