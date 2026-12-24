use crate::helpers::*;
use crate::ids::HOROBIS_WHISPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Horobi's Whisper: If you control a Swamp, destroy target nonblack creature.
// Splice onto Arcane—Exile four cards from your graveyard. (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOROBIS_WHISPER, "Horobi's Whisper", "{1}{B}{B}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane_with(vec![Cost::exile_cards(
            ObjectFilter::card_in_graveyard().you_own(),
            4,
        )]))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::when(
                one_exists(ObjectFilter::permanent().subtype("Swamp").you_control()),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
}
