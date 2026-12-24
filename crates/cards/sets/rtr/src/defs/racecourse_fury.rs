use crate::ids::RACECOURSE_FURY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Racecourse Fury: Enchant land
// Enchanted land has "{T}: Target creature gains haste until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RACECOURSE_FURY,
        "Racecourse Fury",
        "{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            )
            .with_text("{T}: Target creature gains haste until end of turn."),
        ),
    }))
}
