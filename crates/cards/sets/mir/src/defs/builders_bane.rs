use crate::ids::BUILDERS_BANE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Builder's Bane: Destroy X target artifacts. Builder's Bane deals damage to each player equal to the number of artifacts they controlled that were put into a graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BUILDERS_BANE, "Builder's Bane", "{X}{X}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                .exactly(Amount::X),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ThatPlayer),
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Battlefield)
                            .to(FilterZone::Graveyard)
                            .object(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Artifact)
                                    .controlled_by_that_player(),
                            ),
                        window: Window::ThisResolution,
                    },
                }),
            },
        ]),
    )
}
