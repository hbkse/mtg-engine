use crate::helpers::*;
use crate::ids::SHINKA_THE_BLOODSOAKED_KEEP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shinka, the Bloodsoaked Keep: {T}: Add {R}.
// {R}, {T}: Target legendary creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHINKA_THE_BLOODSOAKED_KEEP, "Shinka, the Bloodsoaked Keep")
        .legendary()
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            )
            .with_text("{R}, {T}: Target legendary creature gains first strike until end of turn."),
        )
}
