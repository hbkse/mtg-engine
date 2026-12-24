use crate::helpers::*;
use crate::ids::JUNKTOWN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Junktown: {T}: Add {C}.
// {4}{R}, {T}, Sacrifice this land: Create three Junk tokens. (They're artifacts with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::land(JUNKTOWN, "Junktown")
.with_ability(Ability::tap_for_mana(ManaType::Colorless))
.with_ability(
    Ability::activated(
        vec![mana("{4}{R}"), Cost::Tap, Cost::SacrificeThis],
        vec![],
        Effect::create_tokens(token("pip", token_ids::JUNK), 3),
    )
    .with_text("{4}{R}, {T}, Sacrifice this land: Create three Junk tokens. (They're artifacts with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
)
}
