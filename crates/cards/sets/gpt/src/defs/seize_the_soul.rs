use crate::helpers::*;
use crate::ids::SEIZE_THE_SOUL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seize the Soul: Destroy target nonwhite, nonblack creature. Create a 1/1 white Spirit creature token with flying.
// Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)
// When the creature this card haunts dies, destroy target nonwhite, nonblack creature. Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    let target = || {
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_color(Color::White)
                .not_color(Color::Black),
        )]
    };
    // GPT has no token set: the Spirit shows its DKA printing.
    let effect = || {
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        ])
    };
    CardDefinition::instant(SEIZE_THE_SOUL, "Seize the Soul", "{2}{B}{B}")
        .spell(target(), effect())
        .with_ability(Ability::haunt_spell())
        .with_ability(Ability::when_haunted_dies(target(), effect()).with_text(
            "When the creature this card haunts dies, destroy target nonwhite, nonblack creature. Create a 1/1 white Spirit creature token with flying.",
        ))
}
