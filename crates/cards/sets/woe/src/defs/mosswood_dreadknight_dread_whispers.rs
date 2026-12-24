use crate::helpers::*;
use crate::ids::MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mosswood Dreadknight: Trample
// When this creature dies, you may cast it from your graveyard as an Adventure until the end of your next turn.
// // Dread Whispers: You draw a card and you lose 1 life. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS,
        "Mosswood Dreadknight",
        "{1}{G}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_keywords(&[Trample])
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
        .with_text("When this creature dies, you may cast it from your graveyard as an Adventure until the end of your next turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(
            MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS,
            "Dread Whispers",
            "{1}{B}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        ),
    )
}
