use crate::helpers::*;
use crate::ids::PREPARE_FIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Prepare // Fight
// Prepare ({1}{W}, Instant): Untap target creature. It gets +2/+2 and gains lifelink until end of turn.
// Fight ({3}{G}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Target creature you control fights target creature an opponent controls.
pub fn card() -> CardDefinition {
    let id = PREPARE_FIGHT;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Prepare", "{1}{W}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        ),
        CardDefinition::sorcery(id, "Fight", "{3}{G}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::object(opponents_creature()),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ),
    )
}
