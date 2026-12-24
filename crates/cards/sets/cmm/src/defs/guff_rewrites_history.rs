use crate::helpers::*;
use crate::ids::GUFF_REWRITES_HISTORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Guff Rewrites History: For each player, choose target nonenchantment, nonland permanent that player controls. Those permanents' owners shuffle them into their libraries. Each player who controlled one of those permanents exiles cards from the top of their library until they exile a nonland card, then puts the rest on the bottom of their library in a random order. Each player may cast the nonland card they exiled without paying its mana cost.
pub fn card() -> CardDefinition {
    let a_permanent = || nonland_permanent().not_type(CardType::Enchantment);
    // "The nonland card they exiled": from their library as this resolves.
    let their_nonland_card = || {
        ObjectFilter::card_in_exile()
            .not_type(CardType::Land)
            .owned_by(ControllerFilter::ThatPlayer)
            .with(Predicate::EventsThisTurn {
                event: Box::new(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Exile),
                ),
                role: EventRole::Object,
                min: 1,
                max: None,
                window: Window::ThisResolution,
            })
    };
    // Rule 608.2h: whoever controlled it as it last existed.
    let controlled = |target| {
        Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::ControllerOfTarget(target))
    };
    CardDefinition::instant(GUFF_REWRITES_HISTORY, "Guff Rewrites History", "{2}{R}").spell(
        // Rule 601.2c: one target for each player who controls such a
        // permanent.
        vec![
            TargetSpec::object(a_permanent().you_control()).if_able(),
            TargetSpec::object(a_permanent().opponent_controls()).if_able(),
        ],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::Shuffled,
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Any(vec![controlled(0), controlled(1)]),
                    Effect::seq(vec![
                        Effect::ExileFromTopUntil {
                            player: PlayerRef::ThatPlayer,
                            until: ExileUntil::Matching(
                                ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                            ),
                            with_source: false,
                        }
                        .named("exiled"),
                        Effect::PutIntoLibrary {
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .with_type(CardType::Land)
                                    .among(Objects::named("exiled")),
                            ),
                            position: LibraryPosition::BottomInRandomOrder,
                        },
                    ]),
                )),
            },
            // Rules 101.4, 608.2g: in turn order.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::CastIfAble {
                    less: 0,
                    what: Objects::Matching(their_nonland_card()),
                    player: PlayerRef::ThatPlayer,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                }),
            },
        ]),
    )
}
