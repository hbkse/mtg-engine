use crate::ids::PSIONIC_RITUAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psionic Ritual: Replicate—Tap an untapped Horror you control. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Exile target instant or sorcery card from a graveyard and copy it. You may cast the copy without paying its mana cost.
// Exile Psionic Ritual.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSIONIC_RITUAL, "Psionic Ritual", "{4}{U}{U}")
        // Rules 702.56a / 118.8.
        .with_ability(Ability::replicate_with(vec![Cost::tap_matching(
            ObjectFilter::permanent().subtype("Horror"),
            1,
        )]))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rules 707.12 / 608.2g: copy it, then cast the copy free.
                Effect::cast_copy_of(Objects::named("exiled"), true),
                Effect::exile(Objects::This),
            ]),
        )
}
