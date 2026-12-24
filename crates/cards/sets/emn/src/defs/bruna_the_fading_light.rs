use crate::ids::{BRISELA_VOICE_OF_NIGHTMARES, BRUNA_THE_FADING_LIGHT, GISELA_THE_BROKEN_BLADE};
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bruna, the Fading Light: When you cast this spell, you may return target Angel or Human creature card from your graveyard to the battlefield.
// Flying, vigilance
// (Melds with Gisela, the Broken Blade.)
// The meld reminder text is not rules text; the meld pair is card data
// (rule 713.1): Gisela's ability melds them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUNA_THE_FADING_LIGHT,
        "Bruna, the Fading Light",
        "{5}{W}{W}",
        &["Angel", "Horror"],
        5,
        7,
    )
    .legendary()
    .melds_with(GISELA_THE_BROKEN_BLADE, BRISELA_VOICE_OF_NIGHTMARES)
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with(mtg_engine_core::target::Predicate::Type(vec![CardType::Creature]))
                    .subtype("Angel")
                    .subtype("Human"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("When you cast this spell, you may return target Angel or Human creature card from your graveyard to the battlefield."),
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
