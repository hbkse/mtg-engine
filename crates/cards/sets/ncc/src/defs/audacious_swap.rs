use crate::ids::AUDACIOUS_SWAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Audacious Swap: Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell and you may choose a new target for the copy.)
// The owner of target nonenchantment permanent shuffles it into their library, then exiles the top card of their library. If it's a land card, they put it onto the battlefield. Otherwise, they may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AUDACIOUS_SWAP, "Audacious Swap", "{3}{R}")
        .with_ability(Ability::casualty(2))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Enchantment),
            )],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Shuffled,
                },
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::OwnerOfTarget(0),
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    },
                    // Rule 608.2c: that player puts it there.
                    Effect::performed_by(
                        PlayerRef::OwnerOfTarget(0),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                    // Rule 608.2g: cast as part of the resolution.
                    Effect::may_cast(Objects::named("exiled"), true)
                        .cast_by(PlayerRef::OwnerOfTarget(0)),
                ),
            ]),
        )
}
