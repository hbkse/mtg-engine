use crate::ids::JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jorn, God of Winter: Whenever Jorn attacks, untap each snow permanent you control.
// // Kaldring, the Rimestaff: {T}: You may play target snow permanent card from your graveyard this turn. If you do, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF,
        "Jorn, God of Winter",
        "{2}{G}",
        &["God"],
        3,
        3,
    )
    .legendary()
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::when_attacks(Effect::Untap(Objects::Matching(
            ObjectFilter::permanent()
                .supertype(Supertype::Snow)
                .you_control(),
        )))
        .with_text("Whenever Jorn attacks, untap each snow permanent you control."),
    )
    .with_modal_back_face(
        CardDefinition::artifact(
            JORN_GOD_OF_WINTER_KALDRING_THE_RIMESTAFF,
            "Kaldring, the Rimestaff",
            "{1}{U}{B}",
        )
        .legendary()
        .with_supertype(Supertype::Snow)
        .with_ability(
            // Rules 601.3 / 614.1c: a permission for this turn; the
            // permanent it becomes enters tapped.
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .supertype(Supertype::Snow)
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                            CardType::Planeswalker,
                            CardType::Battle,
                        ]),
                )],
                Effect::MayPlay {
                    what: Objects::Target(0),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        permanents_enter_tapped: true,
                        ..Default::default()
                    },
                },
            )
            .with_text("{T}: You may play target snow permanent card from your graveyard this turn. If you do, it enters tapped."),
        ),
    )
}
