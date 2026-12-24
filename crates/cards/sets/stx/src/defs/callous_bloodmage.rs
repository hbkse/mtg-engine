use crate::helpers::*;
use crate::ids::CALLOUS_BLOODMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Callous Bloodmage: When this creature enters, choose one —
// • Create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
// • You draw a card and you lose 1 life.
// • Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLOUS_BLOODMAGE,
        "Callous Bloodmage",
        "{2}{B}",
        &["Vampire", "Warlock"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(
                        token(
                            "stx",
                            token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                        ),
                        1,
                    ),
                ),
                (
                    vec![],
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .owned_by(mtg_engine_core::target::ControllerFilter::TargetPlayer(0)),
                    )),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
