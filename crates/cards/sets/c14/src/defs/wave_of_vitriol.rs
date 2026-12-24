use crate::helpers::*;
use crate::ids::WAVE_OF_VITRIOL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Wave of Vitriol: Each player sacrifices all artifacts, enchantments, and nonbasic lands they control. For each land sacrificed this way, its controller may search their library for a basic land card and put it onto the battlefield tapped. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    // The lands that player sacrificed this way, each its controller's.
    let lands_sacrificed = || Amount::CountEvents {
        event: EventFilter::new(EventKind::Sacrificed)
            .object(land())
            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
        window: Window::ThisResolution,
    };
    CardDefinition::sorcery(WAVE_OF_VITRIOL, "Wave of Vitriol", "{5}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    artifact_or_enchantment(),
                    land().not_supertype(Supertype::Basic),
                ])),
                PlayerRef::EachPlayer,
            ),
            // One card for each of those lands, or fewer; a player who doesn't
            // search doesn't shuffle.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: lands_sacrificed(),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::basic_land_card_in_library(),
                            max: lands_sacrificed(),
                            together: vec![],
                            destination: CardDestination::BattlefieldTapped,
                        }),
                    },
                )),
            },
        ]),
    )
}
