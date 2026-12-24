use crate::helpers::*;
use crate::ids::ETRATA_THE_SILENCER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Etrata, the Silencer: Etrata can't be blocked.
// Whenever Etrata deals combat damage to a player, exile target creature that player controls and put a hit counter on that card. That player loses the game if they own three or more exiled cards with hit counters on them. Etrata's owner shuffles Etrata into their library.
pub fn card() -> CardDefinition {
    let hit = || CounterKind::Named("hit".to_string());
    CardDefinition::creature(
        ETRATA_THE_SILENCER,
        "Etrata, the Silencer",
        "{2}{U}{B}",
        &["Vampire", "Assassin"],
        3,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer),
            )],
            // Target 0 is the chosen creature, 1 Etrata, 2 the damaged
            // player.
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutCounters {
                    on: Objects::named("exiled"),
                    counter: hit(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::in_zone(FilterZone::Exile)
                                .owned_by(ControllerFilter::TriggeringPlayer)
                                .with_counter(hit())
                                // Tokens cease to exist (111.7): they don't count.
                                .token(false),
                        ),
                        n: 3,
                    },
                    Effect::LoseGame {
                        player: PlayerRef::Triggering,
                    },
                ),
                // Rule 701.24a: put into its owner's library, then shuffled.
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
        .with_text("Whenever Etrata deals combat damage to a player, exile target creature that player controls and put a hit counter on that card. That player loses the game if they own three or more exiled cards with hit counters on them. Etrata's owner shuffles Etrata into their library."),
    )
}
