use crate::ids::PSYCHIC_SPEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Psychic Spear: Target player reveals their hand. You choose a Spirit or Arcane card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_SPEAR, "Psychic Spear", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand()
                    .any_of(vec![
                        ObjectFilter::card_in_hand().subtype("Spirit"),
                        ObjectFilter::card_in_hand().subtype("Arcane"),
                    ])
                    .owned_by(ControllerFilter::TargetPlayer(0)),
                1,
            )
            .named("chosen"),
            Effect::DiscardObjects(Objects::named("chosen")),
        ]),
    )
}
