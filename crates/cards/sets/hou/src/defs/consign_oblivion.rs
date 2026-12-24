use crate::helpers::*;
use crate::ids::CONSIGN_OBLIVION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Consign // Oblivion
// Consign ({1}{U}, Instant): Return target nonland permanent to its owner's hand.
// Oblivion ({4}{B}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Target opponent discards two cards.
pub fn card() -> CardDefinition {
    let id = CONSIGN_OBLIVION;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Consign", "{1}{U}").spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Oblivion", "{4}{B}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::opponent()],
                discard_for(2, PlayerRef::Target(0)),
            ),
    )
}
