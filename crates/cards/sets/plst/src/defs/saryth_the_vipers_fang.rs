use crate::helpers::*;
use crate::ids::SARYTH_THE_VIPERS_FANG;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saryth, the Viper's Fang: Other tapped creatures you control have deathtouch.
// Other untapped creatures you control have hexproof.
// {1}, {T}: Untap another target creature or land you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARYTH_THE_VIPERS_FANG,
        "Saryth, the Viper's Fang",
        "{2}{G}{G}",
        &["Human", "Warlock"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other().tapped(true),
        ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other().tapped(false),
        ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Land])
                    .you_control()
                    .other(),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Untap another target creature or land you control."),
    )
}
