use crate::ids::GNOSTRO_VOICE_OF_THE_CRAGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gnostro, Voice of the Crags: {T}: Choose one. X is the number of spells you've cast this turn.
// • Scry X.
// • Gnostro deals X damage to target creature.
// • You gain X life.
pub fn card() -> CardDefinition {
    // Rule 608.2h: counted as the ability resolves.
    let x = || Amount::spells_cast_this_turn(ObjectFilter::spell());
    CardDefinition::creature(
        GNOSTRO_VOICE_OF_THE_CRAGS,
        "Gnostro, Voice of the Crags",
        "{1}{U}{R}{W}",
        &["Chimera"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rules 700.2 / 700.2a: the mode is chosen as it's activated.
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![], Effect::scry(x())),
                SpellMode::new(
                    vec![TargetSpec::creature()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: x(),
                    },
                ),
                SpellMode::new(
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: x(),
                    },
                ),
            ],
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::seq(vec![]))
        })
        .with_text("{T}: Choose one. X is the number of spells you've cast this turn."),
    )
}
