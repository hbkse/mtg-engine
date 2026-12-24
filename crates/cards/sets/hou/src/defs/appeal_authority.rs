use crate::helpers::*;
use crate::ids::APPEAL_AUTHORITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Appeal // Authority
// Appeal ({G}, Sorcery): Until end of turn, target creature gains trample and gets +X/+X, where X is the number of creatures you control.
// Authority ({1}{W}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Tap up to two target creatures your opponents control. Creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    let id = APPEAL_AUTHORITY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Appeal", "{G}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: count(creatures_you_control()),
                    toughness: count(creatures_you_control()),
                },
            ]),
        ),
        CardDefinition::sorcery(id, "Authority", "{1}{W}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(2))],
                Effect::seq(vec![
                    Effect::Tap(Objects::EachTarget),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Vigilance,
                    ),
                ]),
            ),
    )
}
