use crate::helpers::*;
use crate::ids::RATADRABIK_OF_URBORG;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ratadrabik of Urborg: Vigilance, ward {2}
// Other Zombies you control have vigilance.
// Whenever another legendary creature you control dies, create a token that's a copy of that creature, except it's not legendary and it's a 2/2 black Zombie in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATADRABIK_OF_URBORG,
        "Ratadrabik of Urborg",
        "{2}{W}{B}",
        &["Zombie", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Zombie")
            .you_control()
            .other(),
        ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
    }))
    .with_ability(
        // Rules 603.10a, 707.9b: the card in the graveyard is copied as it
        // last existed on the battlefield.
        Ability::triggered(
            Trigger::dies(
                creatures_you_control()
                    .supertype(Supertype::Legendary)
                    .other(),
            ),
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Triggering,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    not_legendary: true,
                    power_toughness: Some((2, 2)),
                    add_colors: vec![Color::Black],
                    add_subtypes: vec!["Zombie".into()],
                    ..Default::default()
                },
},
        )
        .with_text("Whenever another legendary creature you control dies, create a token that's a copy of that creature, except it's not legendary and it's a 2/2 black Zombie in addition to its other colors and types."),
    )
}
