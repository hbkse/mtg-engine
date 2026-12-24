use crate::ids::PANOPTIC_MIRROR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Panoptic Mirror: Imprint — {X}, {T}: You may exile an instant or sorcery card with mana value X from your hand.
// At the beginning of your upkeep, you may copy a card exiled with this artifact. If you do, you may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PANOPTIC_MIRROR, "Panoptic Mirror", "{5}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{X}").unwrap()), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .mana_value_amount(Amount::X),
                    min: 0,
                    max: 1,
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Imprint — {X}, {T}: You may exile an instant or sorcery card with mana value X from your hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 608.2g: the copy is cast during the resolution,
                // in the upkeep, a sorcery included.
                Effect::Optional {
                    effect: Box::new(Effect::cast_copy_of(Objects::ExiledWithThis, true)),
                },
            )
            .with_text("At the beginning of your upkeep, you may copy a card exiled with this artifact. If you do, you may cast the copy without paying its mana cost."),
        )
}
