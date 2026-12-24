use crate::helpers::*;
use crate::ids::TAIGAM_OJUTAI_MASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Taigam, Ojutai Master: Instant, sorcery, and Dragon spells you control can't be countered.
// Whenever you cast an instant or sorcery spell from your hand, if Taigam attacked this turn, that spell gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAIGAM_OJUTAI_MASTER,
        "Taigam, Ojutai Master",
        "{2}{W}{U}",
        &["Human", "Monk"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().you_control().any_of(vec![
            instant_or_sorcery_spell(),
            ObjectFilter::spell().subtype("Dragon"),
        ]),
    )))
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::You, instant_or_sorcery_spell().cast_from_hand()),
            // Rule 608.2h: it may have left the battlefield since.
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
            ),
            vec![],
            // Rule 702.88a: the spell gains rebound.
            Effect::gain_keyword(Objects::Triggering, Keyword::Rebound),
        )
        .with_text("Whenever you cast an instant or sorcery spell from your hand, if Taigam attacked this turn, that spell gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)"),
    )
}
