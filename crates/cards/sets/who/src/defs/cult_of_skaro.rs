use crate::helpers::*;
use crate::ids::CULT_OF_SKARO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cult of Skaro: Whenever Cult of Skaro attacks, choose one at random —
// • Thay — Put a +1/+1 counter on each artifact creature you control.
// • Caan — Draw two cards.
// • Sec — Create a 3/3 black Dalek artifact creature token with menace.
// • Jast — Each opponent loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULT_OF_SKARO,
        "Cult of Skaro",
        "{1}{U}{B}{R}",
        &["Dalek"],
        4,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        // Rule 700.2b: the mode is chosen as the ability is put on the stack.
        Ability::triggered_modal(
            Trigger::this_attacks(),
            None,
            vec![
                (
                    vec![],
                    plus_one_counter_on(Objects::Matching(
                        ObjectFilter::creature()
                            .with(Predicate::Type(vec![CardType::Artifact]))
                            .you_control(),
                    )),
                ),
                (vec![], Effect::draw(2)),
                (
                    vec![],
                    Effect::create_tokens(token("who", token_ids::DALEK), 1),
                ),
                (vec![], lose(4, PlayerRef::EachOpponent)),
            ],
            false,
        )
        .modes_at_random()
        .with_text("Whenever Cult of Skaro attacks, choose one at random —\n• Thay — Put a +1/+1 counter on each artifact creature you control.\n• Caan — Draw two cards.\n• Sec — Create a 3/3 black Dalek artifact creature token with menace.\n• Jast — Each opponent loses 4 life."),
    )
}
