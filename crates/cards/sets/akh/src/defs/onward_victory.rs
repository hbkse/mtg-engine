use crate::ids::ONWARD_VICTORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Onward // Victory
// Onward ({2}{R}, Instant): Target creature gets +X/+0 until end of turn, where X is its power.
// Victory ({2}{W}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    let id = ONWARD_VICTORY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Onward", "{2}{R}").spell(
            vec![TargetSpec::creature()],
            // Rule 608.2h: X is its power as this resolves.
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
                toughness: Amount::Fixed(0),
            },
        ),
        CardDefinition::sorcery(id, "Victory", "{2}{W}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            ),
    )
}
