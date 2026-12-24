use crate::helpers::*;
use crate::ids::NEVER_RETURN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Never // Return
// Never ({1}{B}{B}, Sorcery): Destroy target creature or planeswalker.
// Return ({3}{B}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Exile target card from a graveyard. Create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    let id = NEVER_RETURN;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Never", "{1}{B}{B}").spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Return", "{3}{B}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::create_tokens(token("akh", token_ids::ZOMBIE_2_2_BLACK), 1),
                ]),
            ),
    )
}
