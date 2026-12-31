use crate::helpers::*;
use crate::ids::THE_MYCOTYRANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Mycotyrant: Trample
// The Mycotyrant's power and toughness are each equal to the number of creatures you control that are Fungi and/or Saprolings.
// At the beginning of your end step, create X 1/1 black Fungus creature tokens with "This token can't block," where X is the number of times you descended this turn. (You descend each time a permanent card is put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    let fungi = || {
        count(
            ObjectFilter::permanent()
                .you_control()
                .subtype("Fungus")
                .subtype("Saproling"),
        )
    };
    CardDefinition::creature(
        THE_MYCOTYRANT,
        "The Mycotyrant",
        "{1}{B}{G}",
        &["Elder", "Fungus"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: fungi(),
            toughness: fungi(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("lci", token_ids::FUNGUS),
                Amount::times_descended_this_turn(),
            ),
        )
        .with_text("At the beginning of your end step, create X 1/1 black Fungus creature tokens with \"This token can't block,\" where X is the number of times you descended this turn."),
    )
}
