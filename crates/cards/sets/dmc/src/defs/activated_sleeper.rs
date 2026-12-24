use crate::helpers::*;
use crate::ids::ACTIVATED_SLEEPER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Activated Sleeper: Flash
// You may have this creature enter as a copy of any creature card in a graveyard that was put there from the battlefield this turn, except it's a Phyrexian in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACTIVATED_SLEEPER,
        "Activated Sleeper",
        "{2}{B}",
        &["Phyrexian", "Shapeshifter"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flash])
    // Rules 614.1c, 707.5, 707.9b.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .put_into_graveyard_from_battlefield_this_turn(),
        except: CopyExceptions {
            add_subtypes: strings(&["Phyrexian"]),
            ..Default::default()
        },
        then: None,
    }))
}
