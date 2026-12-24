use crate::ids::RISE_TO_GLORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rise to Glory: Choose one or both —
// • Return target creature card from your graveyard to the battlefield.
// • Return target Aura card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let put = |what: Objects| Effect::PutOntoBattlefield {
        what,
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    CardDefinition::sorcery(RISE_TO_GLORY, "Rise to Glory", "{3}{W}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .with_type(CardType::Creature),
                    )],
                    put(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().you_own().subtype("Aura"),
                    )],
                    put(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
