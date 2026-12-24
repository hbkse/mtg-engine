use crate::helpers::*;
use crate::ids::ICH_TEKIK_SALVAGE_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ich-Tekik, Salvage Splicer: When Ich-Tekik enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// Whenever an artifact is put into a graveyard from the battlefield, put a +1/+1 counter on Ich-Tekik and a +1/+1 counter on each Golem you control.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICH_TEKIK_SALVAGE_SPLICER,
        "Ich-Tekik, Salvage Splicer",
        "{4}{G}",
        &["Phyrexian", "Human", "Artificer"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("cmr", token_ids::PHYREXIAN_GOLEM),
            1,
        ))
        .with_text(
            "When Ich-Tekik enters, create a 3/3 colorless Phyrexian Golem artifact creature token.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                plus_one_counter(Objects::Matching(
                    ObjectFilter::permanent().subtype("Golem").you_control(),
                )),
            ]),
        )
        .with_text("Whenever an artifact is put into a graveyard from the battlefield, put a +1/+1 counter on Ich-Tekik and a +1/+1 counter on each Golem you control."),
    )
}
