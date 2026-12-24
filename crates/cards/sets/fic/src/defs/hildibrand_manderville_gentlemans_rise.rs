use crate::helpers::*;
use crate::ids::HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Hildibrand Manderville: Creature tokens you control get +1/+1.
// When Hildibrand Manderville dies, you may cast it from your graveyard as an Adventure until the end of your next turn.
// // Gentleman's Rise: Create a 2/2 black Zombie creature token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE,
        "Hildibrand Manderville",
        "{1}{W}",
        &["Human", "Detective"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().token(true), 1, 1))
    .with_ability(
        // Rules 601.3, 716.3a: the permission allows only casting it as
        // its Adventure (the spell as proposed is its inset spell); 716.3d:
        // that Adventure is then exiled as it resolves.
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::when(
                // "From your graveyard": not if it went to another player's
                // (it was under your control, not yours).
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::card_in_graveyard().you_own(),
                },
                Effect::MayPlay {
                    what: Objects::This,
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        spells: Some(ObjectFilter::spell().subtype("Adventure")),
                        ..PlayTerms::default()
                    },
                },
            ),
        )
        .with_text("When Hildibrand Manderville dies, you may cast it from your graveyard as an Adventure until the end of your next turn."),
    )
    .with_adventure(
        CardDefinition::instant(
            HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE,
            "Gentleman's Rise",
            "{2}{B}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::create_tokens(token("fic", token_ids::ZOMBIE_2_2_BLACK), 1),
        ),
    )
}
