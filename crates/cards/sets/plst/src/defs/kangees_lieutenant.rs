use crate::ids::KANGEES_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kangee's Lieutenant: Flying
// Whenever this creature attacks, attacking creatures with flying get +1/+1 until end of turn.
// Encore {5}{W} ({5}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KANGEES_LIEUTENANT,
        "Kangee's Lieutenant",
        "{2}{W}",
        &["Bird", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::pump(
                Objects::Matching(
                    ObjectFilter::creature()
                        .attacking()
                        .with_keyword(Keyword::Flying),
                ),
                1,
                1,
            ),
        )
        .with_text("Whenever this creature attacks, attacking creatures with flying get +1/+1 until end of turn."),
    )
    .with_ability(Ability::encore("{5}{W}"))
}
