use crate::ids::EXPOSE_THE_CULPRIT;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Expose the Culprit: Choose one or both —
// • Turn target face-down creature face up.
// • Exile any number of face-up creatures you control with disguise in a face-down pile, shuffle that pile, then cloak them. (To cloak a card, put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPOSE_THE_CULPRIT, "Expose the Culprit", "{1}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::creature().face_down(true))],
                    // Rule 708.8.
                    Effect::TurnFaceUp(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::choose_any_number(
                            PlayerRef::Controller,
                            ObjectFilter::creature()
                                .you_control()
                                .face_down(false)
                                .with_keyword_ability(KeywordAbility::Disguise, true),
                        )
                        .named("chosen"),
                        // Rule 406.3: a face-down pile, shuffled.
                        Effect::ExileFaceDown(Objects::named("chosen")).named("exiled"),
                        Effect::ShufflePile(Objects::named("exiled")).named("put away"),
                        // Rules 701.58a, 701.58e.
                        Effect::cloak(Objects::named("put away")),
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
}
