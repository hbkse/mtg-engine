use crate::ids::QUICKSILVER_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Quicksilver Elemental: {U}: This creature gains all activated abilities of target creature until end of turn. (If any of the abilities use that creature's name, use this creature's name instead.) You may spend blue mana as though it were mana of any color to pay the activation costs of this creature's abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_ELEMENTAL,
        "Quicksilver Elemental",
        "{3}{U}{U}",
        &["Elemental"],
        3,
        4,
    )
    .with_ability(
        // Rules 613.1f / 607.5.
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{U}").unwrap())],
            vec![TargetSpec::creature()],
            Effect::GainActivatedAbilities {
                what: Objects::This,
                from: Objects::Target(0),
                any_color_from: None,
            },
        )
        .with_text("{U}: This creature gains all activated abilities of target creature until end of turn."),
    )
    .with_ability(Ability::Static(StaticAbility::SpendAsThoughAnyColor {
 any_type: false,
        mana: Some(Color::Blue),
        abilities_of: ObjectFilter::attached_self(),
    }))
}
