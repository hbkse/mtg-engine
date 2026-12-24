use crate::helpers::*;
use crate::ids::FIRECAT_BLITZ;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Firecat Blitz: Create X 1/1 red Elemental Cat creature tokens with haste. Exile them at the beginning of the next end step.
// Flashback—{R}{R}, Sacrifice X Mountains. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let cat =
        CardDefinition::creature_token("Elemental Cat", &[Color::Red], &["Elemental", "Cat"], 1, 1)
            .with_keywords(&[Keyword::Haste]);
    CardDefinition::sorcery(FIRECAT_BLITZ, "Firecat Blitz", "{X}{R}{R}")
        // No printed token.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(PlayerRef::Controller, cat, Amount::X).named("created"),
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_ability(Ability::flashback("{R}{R}"))
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::FlashbackAdditionalCost(Cost::SacrificeX(
            ObjectFilter::permanent().subtype("Mountain").you_control(),
        )))
}
