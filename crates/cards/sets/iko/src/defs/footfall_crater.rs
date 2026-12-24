use crate::ids::FOOTFALL_CRATER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Footfall Crater: Enchant land
// Enchanted land has "{T}: Target creature gains trample and haste until end of turn."
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FOOTFALL_CRATER,
        "Footfall Crater",
        "{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("{T}: Target creature gains trample and haste until end of turn."),
        ),
    }))
    .with_ability(Ability::cycling("{1}"))
}
