use crate::helpers::*;
use crate::ids::GHIRED_MIRROR_OF_THE_WILDS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghired, Mirror of the Wilds: Haste
// Nontoken creatures you control have "{T}: Create a token that's a copy of target token you control that entered this turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHIRED_MIRROR_OF_THE_WILDS,
        "Ghired, Mirror of the Wilds",
        "{R}{G}{W}",
        &["Human", "Shaman"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().token(false),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .token(true)
                        .you_control()
                        .entered_zone_this_turn(),
                )],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
},
            )
            .with_text("{T}: Create a token that's a copy of target token you control that entered this turn."),
        ),
    }))
}
