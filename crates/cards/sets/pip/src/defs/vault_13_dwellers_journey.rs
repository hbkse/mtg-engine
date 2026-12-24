use crate::ids::VAULT_13_DWELLERS_JOURNEY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vault 13: Dweller's Journey: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — For each player, exile up to one other target enchantment or creature that player controls until this Saga leaves the battlefield.
// II — You gain 2 life and scry 2.
// III — Return two cards exiled with this Saga to the battlefield under their owners' control and put the rest on the bottom of their owners' libraries.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::saga(VAULT_13_DWELLERS_JOURNEY, "Vault 13: Dweller's Journey", "{3}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Enchantment, CardType::Creature])
                        .other(),
                )
                .one_per_controller()],
                Effect::Exile {
                    what: Objects::EachTarget,
                    until_source_leaves: true,
                },
            )
            .with_text("I — For each player, exile up to one other target enchantment or creature that player controls until this Saga leaves the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::scry(2)]),
            )
            .with_text("II — You gain 2 life and scry 2."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, exiled(), 2).named("chosen"),
                    // "The rest", fixed before any of them moves.
                    Effect::call(
                        "rest",
                        Objects::Matching(exiled().other_than(Objects::named("chosen"))),
                    ),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::named("rest"),
                        position: LibraryPosition::BottomArrangedByOwner,
                    },
                ]),
            )
            .with_text("III — Return two cards exiled with this Saga to the battlefield under their owners' control and put the rest on the bottom of their owners' libraries."),
        )
}
