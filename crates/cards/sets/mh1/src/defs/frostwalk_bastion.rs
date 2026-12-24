use crate::helpers::*;
use crate::ids::FROSTWALK_BASTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Frostwalk Bastion: {T}: Add {C}.
// {1}{S}: Until end of turn, this land becomes a 2/3 Construct artifact creature. It's still a land. ({S} can be paid with one mana from a snow source.)
// Whenever this land deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(FROSTWALK_BASTION, "Frostwalk Bastion")
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{S}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact, CardType::Creature],
                    add_subtypes: strings(&["Construct"]),
                    set_base_pt: Some((2, 3)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}{S}: Until end of turn, this land becomes a 2/3 Construct artifact creature. It's still a land."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            tap_and_hold_down(),
        )
        .with_text("Whenever this land deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."),
    )
}
