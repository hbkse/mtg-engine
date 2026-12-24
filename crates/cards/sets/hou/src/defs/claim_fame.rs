use crate::helpers::*;
use crate::ids::CLAIM_FAME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Claim // Fame
// Claim ({B}, Sorcery): Return target creature card with mana value 2 or less from your graveyard to the battlefield.
// Fame ({1}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Target creature gets +2/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    let id = CLAIM_FAME;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Claim", "{B}").spell(
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(2),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Fame", "{1}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            ),
    )
}
