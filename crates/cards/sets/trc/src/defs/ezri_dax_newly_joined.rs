use crate::ids::EZRI_DAX_NEWLY_JOINED;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Ezri Dax, Newly Joined: Flash
// You may have Ezri Dax enter as a copy of any creature card in your graveyard that was put there from the battlefield this turn, except her name is Ezri Dax, Newly Joined and she's a legendary Trill in addition to her other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZRI_DAX_NEWLY_JOINED,
        "Ezri Dax, Newly Joined",
        "{1}{W}",
        &["Trill", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    // Rules 614.1c / 707.5: a replacement effect as it enters; 707.9b: the
    // exceptions.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .you_own()
            .put_into_graveyard_from_battlefield_this_turn(),
        except: CopyExceptions {
            name: Some("Ezri Dax, Newly Joined".into()),
            add_supertypes: vec![Supertype::Legendary],
            add_subtypes: vec!["Trill".into()],
            ..Default::default()
        },
        then: None,
    }))
}
