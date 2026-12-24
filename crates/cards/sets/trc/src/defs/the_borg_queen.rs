use crate::helpers::*;
use crate::ids::THE_BORG_QUEEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// The Borg Queen: Artifact creatures you control get +2/+2.
// Whenever The Borg Queen enters or attacks, target opponent exiles cards from the top of their library until they exile a creature card. Assimilate that card. They put the rest on the bottom in a random order. (To assimilate a card, put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::creature(
        THE_BORG_QUEEN,
        "The Borg Queen",
        "{4}{W}{U}{B}",
        &["Borg", "Noble"],
        4,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::anthem(artifact_creatures(), 2, 2))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Target(0),
                    until: ExileUntil::Matching(
                        ObjectFilter::card_in_exile().with_type(CardType::Creature),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                // Rule 701.72b: the creature card among them.
                Effect::assimilate_card(Objects::Matching(exiled().with_type(CardType::Creature))),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled().not_type(CardType::Creature)),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever The Borg Queen enters or attacks, target opponent exiles cards from the top of their library until they exile a creature card. Assimilate that card. They put the rest on the bottom in a random order."),
    )
}
