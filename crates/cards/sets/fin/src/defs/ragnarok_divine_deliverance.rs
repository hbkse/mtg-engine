use crate::ids::{FANG_FEARLESS_LCIE, RAGNAROK_DIVINE_DELIVERANCE, VANILLE_CHEERFUL_LCIE};
use mtg_engine_core::ability::Keyword::{Haste, Menace, Reach, Trample, Vigilance};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ragnarok, Divine Deliverance (the combined back face of Vanille,
// Cheerful l'Cie and Fang, Fearless l'Cie, rule 713.1):
// Reach, vigilance, menace, trample, haste
// When Ragnarok dies, destroy target permanent and return target nonlegendary permanent card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGNAROK_DIVINE_DELIVERANCE,
        "Ragnarok, Divine Deliverance",
        "",
        &["Beast", "Avatar"],
        7,
        6,
    )
    .legendary()
    .meld_back_face([VANILLE_CHEERFUL_LCIE, FANG_FEARLESS_LCIE])
    .with_color_indicator(&[Color::Black, Color::Green])
    .with_keywords(&[Reach, Vigilance, Menace, Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![
                TargetSpec::object(ObjectFilter::permanent()),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&CardType::PERMANENT_TYPES)
                        .not_supertype(Supertype::Legendary),
                ),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::PutOntoBattlefield {
                    what: Objects::Target(1),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("When Ragnarok dies, destroy target permanent and return target nonlegendary permanent card from your graveyard to the battlefield."),
    )
}
