use crate::ids::CLASH_OF_ELEMENTS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, LibraryPosition, Objects, PlayerRef,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clash of Elements: Choose target nonland permanent. Its owner may put it on top of their library. If they do, Clash of Elements deals 2 damage to them. If they didn't put the card on top of their library, they put it on the bottom.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLASH_OF_ELEMENTS, "Clash of Elements", "{1}{U}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Land),
        )],
        Effect::seq(vec![
            // Its owner chooses the top (and is dealt 2 damage) or the
            // bottom.
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            }
            .named("put away"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("put away"),
                    filter: ObjectFilter::card_in_library().top_of_library(),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::OwnerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
